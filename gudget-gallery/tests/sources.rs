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
//     Edit Date: Dec 29th, 2026.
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
    ["src", "gudget-model/src", "gudget-plot/src"]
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
//     Edit Date: Dec 29th, 2026.
//==================================================================================================
fn get_comment_fault(line: &str) -> Option<&'static str> {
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
    if words.len() != comment.trim().len() && line.chars().count() != LINE_LENGTH {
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
        "gudget-model/src",
        "gudget-plot/src",
        "gudget-gallery/examples",
        "gudget-gallery/src",
        "gudget-gallery/src/examples",
        "gudget-gallery/tests",
    ] {
        for (path, source) in read_sources(folder) {
            let mut header = None;
            for (index, line) in source.lines().enumerate() {
                let mut report = |fault: &str| {
                    faults.push(format!("{}:{} {fault}", path.display(), index + 1));
                };
                if line.chars().count() > LINE_LENGTH {
                    report("is too long");
                }
                if let Some(fault) = get_comment_fault(line) {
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
fn library_names_no_program() {
    for (path, source) in read_library() {
        // Let the Graphics Card Call a Corner by the Name Its Library Gives It=====================
        let is_shader = path.extension().is_some_and(|end| end == "wgsl")
            || path.ends_with("gudget-model/src/model_gpu.rs");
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
