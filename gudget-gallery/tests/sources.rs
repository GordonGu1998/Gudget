//==================================================================================================
// Import
//==================================================================================================
// Import the Reading of Files======================================================================
use std::fs;
use std::path::{Path, PathBuf};

//==================================================================================================
// Constants
//==================================================================================================
// Define the Longest Line and the Length of Every Comment==========================================
const LINE_LENGTH: usize = 100;

// Define the Words of a Comment Written in Lowercase===============================================
const LOWERCASE: &str = "a an the as and but for or nor of in on at by to from with without into \
    onto over under above below between beside behind around inside outside through across after \
    before during until per along against among beyond near off via within toward";

// Define the Words That Belong to One Program Only=================================================
const PROGRAM_WORDS: &str = "seal seals film films fluid fluids gas ring rings groove grooves \
    rotor stator magnet magnets reynolds vertex vertices";

//==================================================================================================
// Helper Functions
//==================================================================================================
//==================================================================================================
// Function Name: read_sources
//   Description: Read every Rust and shader file of a folder of the project with its path.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn read_sources(folder: &str) -> Vec<(PathBuf, String)> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("..")
        .join(folder);
    let sources: Vec<_> = fs::read_dir(&folder)
        .expect("the folder")
        .map(|entry| entry.expect("the file").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|end| end == "rs" || end == "wgsl")
        })
        .map(|path| (path.clone(), fs::read_to_string(path).expect("the text")))
        .collect();
    assert!(!sources.is_empty(), "{} holds no source", folder.display());
    sources
}

//==================================================================================================
// Function Name: read_library
//   Description: Read the sources of every crate a program can depend on.
//     Edit Date: Dec 30th, 2026.
//==================================================================================================
fn read_library() -> Vec<(PathBuf, String)> {
    ["src", "src/model", "src/plot"]
        .into_iter()
        .flat_map(read_sources)
        .collect()
}

//==================================================================================================
// Function Name: get_words
//   Description: Split a text into words of letters digits and underscores.
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
fn get_words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|word| !word.is_empty())
}

//==================================================================================================
// Function Name: get_comment_fault
//   Description: Name the rule of the comment format a line breaks.
//     Edit Date: Dec 31st, 2026.
//==================================================================================================
fn get_comment_fault(line: &str, is_section: bool) -> Option<&'static str> {
    // Leave the Crate Description and the Lines of a Header Aside==================================
    let comment = line.trim_start().strip_prefix("//")?;
    let is_header = ["Function Name:", "Description:", "Edit Date:"]
        .iter()
        .any(|label| comment.trim_start().starts_with(label));
    if comment.starts_with(['!', '/']) || is_header {
        return None;
    }

    // Accept the Title of a Section and Require the Full Length of Everything Else=================
    let words = comment.trim().trim_end_matches(['=', '-']);
    if words.is_empty() && !comment.is_empty() {
        return (line.chars().count() != LINE_LENGTH).then_some("is not padded to the full length");
    }
    let is_padded = words.len() != comment.trim().len();
    if is_padded == is_section || is_padded && line.chars().count() != LINE_LENGTH {
        return Some("is not padded to the full length");
    }
    if words.contains([',', '.', ':', ';', '"', '\'', '!', '?', '(', ')']) {
        return Some("holds punctuation");
    }
    let is_low = |word: &str| word.starts_with(char::is_lowercase) && !word.contains('_');
    get_words(words)
        .enumerate()
        .any(|(index, word)| {
            is_low(word) && (index == 0 || !LOWERCASE.split_whitespace().any(|low| low == word))
        })
        .then_some("is not in title case")
}

//==================================================================================================
// Tests
//==================================================================================================
#[test]
fn sources_follow_the_format() {
    let mut faults = Vec::new();
    for folder in [
        "src",
        "src/model",
        "src/plot",
        "gudget-gallery/examples",
        "gudget-gallery/src",
        "gudget-gallery/src/examples",
        "gudget-gallery/tests",
    ] {
        for (path, source) in read_sources(folder) {
            let lines: Vec<&str> = source.lines().collect();
            let mut header = None;
            for (index, line) in source.lines().enumerate() {
                let mut report = |fault: &str| {
                    faults.push(format!("{}:{} {fault}", path.display(), index + 1));
                };
                if line.chars().count() > LINE_LENGTH {
                    report("is too long");
                }
                let is_divider = |index: usize| {
                    let line = lines.get(index).unwrap_or(&"").trim_start();
                    line.starts_with("//==") && line.trim_matches('/').trim_matches('=').is_empty()
                };
                let is_section = index > 0 && is_divider(index - 1) && is_divider(index + 1);
                if let Some(fault) = get_comment_fault(line, is_section) {
                    report(fault);
                }

                // Compare the Name in a Header with the Function under It==========================
                if let Some(name) = line.trim_start().strip_prefix("// Function Name: ") {
                    header = Some(name.to_owned());
                }
                let code = line.trim_start().trim_start_matches("pub(crate) ");
                if let Some(rest) = code.trim_start_matches("pub ").strip_prefix("fn ")
                    && let Some(name) = header.take()
                    && get_words(rest).next() != Some(name.as_str())
                {
                    report("has the header of another function");
                }
            }
        }
    }
    assert!(faults.is_empty(), "\n{}", faults.join("\n"));
}

#[test]
fn every_field_and_choice_has_a_comment() {
    let mut sources = read_library();
    for folder in ["src", "src/examples", "tests"] {
        sources.extend(read_sources(&format!("gudget-gallery/{folder}")));
    }
    let mut faults = Vec::new();
    for (path, source) in &sources {
        let lines: Vec<&str> = source.lines().collect();
        let mut fields: Option<(String, bool)> = None;
        for (index, &line) in lines.iter().enumerate() {
            // Find the Comment above the Help Text and the Attributes of This Line=================
            let code = line.trim_start();
            let is_help = |line: &str| line.trim_start().starts_with("///");
            let is_extra = |line: &str| is_help(line) || line.trim_start().starts_with("#[");
            let count = lines[..index]
                .iter()
                .rev()
                .take_while(|line| is_extra(line))
                .count();
            let extras = &lines[index - count..index];
            let has_comment = index > count && {
                let above = lines[index - count - 1].trim_start();
                above.starts_with("//") && !above.starts_with("//!")
            };
            let mut report = |fault: &str| {
                faults.push(format!("{}:{} {fault}", path.display(), index + 1));
            };

            // Check the Fields of a Structure and the Choices of an Enumeration====================
            let is_choice = if let Some((indent, is_public)) = &fields {
                let rest = line.strip_prefix(&format!("{indent}    ")).unwrap_or("");
                let is_field = rest.starts_with(|c: char| c.is_alphabetic() || c == '@');
                if is_field && !has_comment {
                    report("has no comment");
                }
                *is_public
            } else {
                false
            };

            // Allow a Help Text Only below a Comment on Something Public===========================
            let is_public = code.starts_with("pub ") || is_choice;
            if extras.iter().any(|line| is_help(line)) && !is_extra(line) {
                if !is_public {
                    report("has a help text but is not public");
                }
                if !has_comment && !code.starts_with("pub mod ") {
                    report("has a help text without a comment");
                }
            }

            // Follow Where a Structure or an Enumeration Starts and Ends===========================
            let indent = &line[..line.len() - code.len()];
            let word = code
                .trim_start_matches("pub(crate) ")
                .trim_start_matches("pub ");
            if (word.starts_with("struct ") || word.starts_with("enum ")) && line.ends_with('{') {
                let is_public = code.starts_with("pub ") && word.starts_with("enum ");
                fields = Some((indent.to_owned(), is_public));
            } else if ["}", "};"].contains(&code)
                && fields.as_ref().is_some_and(|(start, _)| start == indent)
            {
                fields = None;
            }
        }
    }
    assert!(faults.is_empty(), "\n{}", faults.join("\n"));
}

#[test]
fn no_module_needs_itself() {
    for (folder, prefix) in [
        ("src", "crate::"),
        ("src/model", "super::"),
        ("src/plot", "super::"),
    ] {
        // Collect the Modules Each Module Imports==================================================
        let modules = read_sources(folder).into_iter().map(|(path, source)| {
            let name = path.file_stem().expect("a name").to_string_lossy();
            let is_code = |line: &&str| !line.trim_start().starts_with("//");
            let uses = source.lines().filter(is_code).filter_map(|line| {
                let start = line.find(prefix)? + prefix.len();
                get_words(&line[start..]).next().map(str::to_owned)
            });
            (name.into_owned(), uses.collect::<Vec<String>>())
        });
        let mut modules: Vec<_> = modules
            .filter(|(name, _)| name != "lib" && name != "mod")
            .collect();

        // Keep Core Widgets Free of Plots and 3D Views and Plots Free of 3D Views==================
        for (name, uses) in &modules {
            if folder == "src" {
                assert!(
                    !uses.iter().any(|u| u == "plot" || u == "model"),
                    "src/{name}.rs imports optional module"
                );
            }
        }
        if folder == "src/plot" {
            for (path, source) in read_sources(folder) {
                let is_code = |line: &&str| !line.trim_start().starts_with("//");
                assert!(
                    !source
                        .lines()
                        .filter(is_code)
                        .any(|l| l.contains("crate::model")),
                    "{} imports model",
                    path.display()
                );
            }
        }

        // Take Away Every Module Which Needs None of the Others until Nothing Changes==============
        let mut num_module = usize::MAX;
        while modules.len() < num_module {
            num_module = modules.len();
            let names: Vec<String> = modules.iter().map(|(name, _)| name.clone()).collect();
            modules.retain(|(_, uses)| uses.iter().any(|module| names.contains(module)));
        }
        let names: Vec<&String> = modules.iter().map(|(name, _)| name).collect();
        assert!(names.is_empty(), "a circle in {folder} holds {names:?}");
    }
}

#[test]
fn library_names_no_program() {
    for (path, source) in read_library() {
        // Let the Graphics Card Call a Corner by the Name Its Library Gives It=====================
        let is_shader = path.extension().is_some_and(|end| end == "wgsl")
            || path.ends_with("src/model/model_gpu.rs");
        for word in get_words(&source).flat_map(|word| word.split('_')) {
            let word = word.to_lowercase();
            let is_foreign = PROGRAM_WORDS.split_whitespace().any(|other| other == word)
                && !(is_shader && word == "vertex");
            assert!(!is_foreign, "{} names {word}", path.display());
        }
    }
}

#[test]
fn every_public_function_is_shown_or_tested() {
    let library = read_library();
    let mut users = read_sources("gudget-gallery/src");
    users.extend(read_sources("gudget-gallery/src/examples"));
    users.extend(read_sources("gudget-gallery/tests"));
    let names = library.iter().flat_map(|(_, source)| {
        source
            .lines()
            .filter_map(|line| line.strip_prefix("pub fn "))
            .filter_map(|rest| get_words(rest).next())
    });
    for name in names {
        // Count a Call in the Library Too Since It Reaches the Gallery through Its Caller==========
        let is_called = |line: &str| {
            !line.contains("//") && !line.contains("fn ") && get_words(line).any(|w| w == name)
        };
        let is_used = library
            .iter()
            .chain(&users)
            .any(|(_, source)| source.lines().any(is_called));
        assert!(is_used, "{name} is neither shown in the gallery nor tested");
    }
}
