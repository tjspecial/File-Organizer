use std::collections::{HashMap, HashSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::process;

fn get_category<'a>(ext: &str, pathways: &HashMap<&'a str, &'a str>) -> &'a str {
    pathways
        .get(ext.to_ascii_lowercase().as_str())
        .map_or("Misc", |v| *v)
}
//it takes an extension and the table. It lowercases the extension, looks it up, and returns the category name, or Misc if there’s no match. The answer comes from the table, which is why the signature ties the returned text to the table.

fn help_remove_brackets(stem: &str) -> &str {
    if stem.ends_with(")") {
        match stem.rfind("(") {
            Some(open_pos) => {
                let text_btw_brackets = &stem[open_pos + 1..stem.len() - 1];

                if !text_btw_brackets.is_empty()
                    && text_btw_brackets.chars().all(|c| c.is_ascii_digit())
                    && open_pos > 0
                {
                    &stem[..open_pos]
                } else {
                    stem
                }
            }
            None => stem,
        }
    } else {
        stem
    }
}
//It takes a stem. If the stem ends with a bracketed number and something sits in front of the bracket, it returns the stem without that bracket. In every other case it returns the stem unchanged, so report(1) becomes report and (1) stays as it is.

fn build_candidate_name(stem: &str, number: u32, ending: &str) -> String {
    let stem_with_removed_bracket_num = help_remove_brackets(stem);

    format!("{}({}){}", stem_with_removed_bracket_num, number, ending)
}
// It takes a stem, a number, and an ending. It strips an old bracket with the helper, then puts the stem, the number in brackets, and the ending together.

fn is_file_hidden(known_file: &str) -> bool {
    known_file.starts_with(".")
}
//answers yes if a name starts with a dot.

fn get_pathways() -> HashMap<&'static str, &'static str> {
    let mut pathways = HashMap::new();
    //the table that maps an extension to a category folder.

    pathways.insert("pdf", "Document");
    pathways.insert("docx", "Document");
    pathways.insert("doc", "Document");
    pathways.insert("xls", "SpreadSheet");
    pathways.insert("xlsx", "SpreadSheet");
    pathways.insert("csv", "SpreadSheet");
    pathways.insert("txt", "Text");
    pathways.insert("rtf", "Text");
    pathways.insert("mp3", "Song");
    pathways.insert("wav", "Song");
    pathways.insert("mkv", "Video");
    pathways.insert("mp4", "Video");
    pathways.insert("pptx", "Presentation");
    pathways.insert("key", "Presentation");
    pathways.insert("exe", "Executable");
    pathways.insert("bat", "Executable");
    pathways.insert("rs", "SourceCode");
    pathways.insert("py", "SourceCode");
    pathways.insert("rar", "Archive");
    pathways.insert("zip", "Archive");
    pathways.insert("jpeg", "Picture");
    pathways.insert("jpg", "Picture");
    pathways.insert("png", "Picture");
    //each extension is paired with a folder name and anything missing falls back to Misc

    pathways
}
//It builds the table of all extensions and their categories, and hands it back.

fn should_skip_this_folder(folder_name: &str, table: &HashMap<&str, &str>) -> bool {
    folder_name.starts_with(".")
        || table.values().any(|v| v.eq_ignore_ascii_case(folder_name))
        || folder_name.eq_ignore_ascii_case("Misc")
}

struct Counters {
    moved: u32,
    failed: u32,
    skipped: u32,
}
//Totals count only. Folders and links are not counted

fn organize_folder(
    folder: &Path,
    extension_table: &HashMap<&str, &str>,
    is_dry_run: bool,
    counters: &mut Counters,
) -> io::Result<()> {
    
    let entries: Vec<PathBuf> = fs::read_dir(folder)?
        .map(|entry_result| entry_result.map(|entry| entry.path()))
        .collect::<std::io::Result<Vec<PathBuf>>>()?;
    //the full paths of everything found directly inside that folder, collected once before the loop

    let mut announced_folders: HashSet<PathBuf> = HashSet::new();
    //category folders already announced as "would be created" in a dry run. It stops the same folder from being announced twice

    let mut promised_destinations: HashSet<PathBuf> = HashSet::new();
    //destination file paths already promised during a dry run. It stops two files being previewed with the same name

    for filename in &entries {
        //the full path of the file being handled right now.

        if filename.is_symlink() {
            eprintln!("Skipping link: {}", filename.display());

            continue;
        }
        //Links are never entered: a link can lead back to a folder above and cause an endless loop

        if filename.is_dir() {
            let Some(subfolder_name) = filename.file_name().and_then(|n| n.to_str()) else {
                continue;
            };

            if should_skip_this_folder(subfolder_name, extension_table) {
                continue;
            }

            match organize_folder(filename, extension_table, is_dry_run, counters) {
                Ok(()) => {}
                Err(e) => {
                    eprintln!("Could not organize {}: {}", filename.display(), e);

                    counters.failed += 1;
                }
            }

            continue;
        }
        //Folders on the skip list are ignored. Every other folder is organized by calling this function again.

        let path_file = match filename.file_name() {
            Some(name) => name,
            None => {
                eprintln!("Path has no valid file name: {:?}", filename);

                counters.failed += 1;

                continue;
            }
        };
        //only the last part of that path, the file’s own name, as an OsStr

        let path_file_to_text = match path_file.to_str() {
            Some(text) => text,
            None => {
                eprintln!("Invalid! {} can't be read as a text", path_file.display());

                counters.failed += 1;

                continue;
            }
        };
        //the same name converted to normal text, used for the hidden-file test.

        if is_file_hidden(path_file_to_text) {
            println!("Skipping hidden file: {}", filename.display());

            counters.skipped += 1;

            continue;
        }
        // If it starts with a dot, print a message, count it as skipped, and move on.

        let ext = filename
            .extension()
            .and_then(|os_str| os_str.to_str())
            .unwrap_or_default();
        //Read the extension in its original case. A file with no extension gives empty text.

        let category = get_category(ext, extension_table);
        //Look up the category.

        let mut target_buff = PathBuf::from(&folder);
        //the first-choice destination, the folder is being organized

        target_buff.push(category);

        target_buff.push(path_file);

        let parent = match target_buff.parent() {
            Some(child) => child,
            None => {
                eprintln!("{:?} is invalid", target_buff);

                counters.failed += 1;

                continue;
            }
        };
        //the category folder inside the target folder, which is the destination minus the file name. The program creates it, or announces it, before moving anything.

        if is_dry_run {
            if !parent.try_exists().unwrap_or(true) && announced_folders.insert(parent.to_owned()) {
                println!("{} would be created", parent.display())
            }

            if parent.try_exists().unwrap_or(false) && !parent.is_dir() {
                eprintln!(
                    "The {} file can't move because the {} file is blocking its path",
                    filename.display(),
                    parent.display()
                );

                counters.failed += 1;

                continue;
            }
            // the preview catches this one predictable failure but can't foresee things like permission errors or a file locked by another program
        } else {
            match fs::create_dir_all(parent) {
                Ok(()) => {}
                Err(e) => {
                    eprintln!("{} unsuccessfully created because {}", parent.display(), e);

                    counters.failed += 1;

                    continue;
                }
            }
        }

        let stem = filename
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        //It is meant for conversion of the stem to text and it can't be realistically triggered because the program has already taken the file's name and converted it to text. Even if it were to trigger, the stem would be empty and a numbered name would come out starting with the bracket, with no text of its own

        let end_of_filename = match filename.extension() {
            Some(end) => format!(".{}", end.display()),

            None => String::new(),
        };
        //the ending to put back after a number, either a dot plus the original-case extension, or empty text. It’s why README(1) has no stray dot.

        let mut collision_counter: u32 = 0;
        //the number used in bracketed names. It starts at 0 and goes up each time a name is taken

        let mut candidate = target_buff.clone();
        //the destination currently being tried. It starts as target_buff and changes until it’s a name that is free on disk and not already promised. It becomes the final destination

        while candidate.try_exists().unwrap_or(true) || promised_destinations.contains(&candidate) {
            collision_counter += 1;

            let new_name = build_candidate_name(stem, collision_counter, &end_of_filename);
            //a temporary file name built on each pass of the loop, such as notes(1).md. It’s put onto candidate

            candidate.set_file_name(new_name);
        }
        //The loop asks whether candidate exists on disk or is in promised_destinations and keeps trying (1), (2) and so on until a name is free on disk and not already promised

        if is_dry_run {
            promised_destinations.insert(candidate.to_owned());

            println!(
                "{} would be moved to {}",
                filename.display(),
                candidate.display()
            );

            counters.moved += 1;
        } else {
            match fs::rename(filename, &candidate) {
                Ok(()) => {}
                Err(e) => {
                    eprintln!("File cannot move because {}", e);

                    counters.failed += 1;

                    continue;
                }
            }

            println!("{} moved to {}", filename.display(), candidate.display());

            counters.moved += 1;
        }
        //the dry run records and prints, and the real run moves and prints
    }

    Ok(())
}

fn main() -> io::Result<()> {
    let extension_table = get_pathways();
    //Build the table and store it. 

    let all_args: Vec<String> = std::env::args().collect();
    // collects every command-line argument as a list, saved so it can be read more than once.

    let is_dry_run = all_args.iter().any(|arg| arg == "--dry-run");
    //true if --dry-run was typed, false otherwise

    let target_dir = match all_args.iter().skip(1).find(|arg| *arg != "--dry-run") {
        Some(folder_path) => folder_path,
        None => {
            eprintln!("No folder given, Usage: file-organizer [--dry-run] <folder>");

            process::exit(1);
        }
    };
    //the folder the user wants organized, which is the first argument that isn't the flag. If there isn’t one, print a usage message to the error stream and exit with status 1.

    let path_of_target_dir = Path::new(&target_dir);

    if !path_of_target_dir.is_dir() {
        eprintln!(
            "{} isn't a folder. Check the spelling and put two dashes before flags, like --dry-run",
            path_of_target_dir.display()
        );

        process::exit(1);
    }
    //Check that the folder is really a folder. If not, print a message and exit with status 1.

    if is_dry_run {
        println!("Running in DRY RUN mode")
    }
    //If it’s a dry run, announce it. This comes after both checks, so the announcement only appears when a real run starts.

    let mut counters = Counters {
        moved: 0,
        failed: 0,
        skipped: 0,
    };

    organize_folder(
        path_of_target_dir,
        &extension_table,
        is_dry_run,
        &mut counters,
    )?;

    println!("Number of files skipped: {}", counters.skipped);

    println!("Number of files failed: {}", counters.failed);

    if is_dry_run {
        println!("Number of files that would have moved: {}", counters.moved)
    } else {
        println!("Number of files moved: {}", counters.moved);
    }

    if counters.failed > 0 {
        process::exit(1)
    }
    //a non-zero status tells scripts that some files failed

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_pdf_category() {
        let new_table = &get_pathways();

        let result = get_category("pdf", new_table);

        assert_eq!(result, "Document");
    }

    #[test]
    fn test_capitals() {
        let new_table = &get_pathways();

        let result = get_category("PNG", new_table);

        assert_eq!(result, "Picture");
    }

    #[test]
    fn test_iso() {
        let new_table = &get_pathways();

        let result = get_category("iso", new_table);

        assert_eq!(result, "Misc");
    }

    #[test]
    fn test_empty() {
        let new_table = &get_pathways();

        let result = get_category("", new_table);

        assert_eq!(result, "Misc");
    }

    #[test]
    fn test_video() {
        let new_table = &get_pathways();

        let result = get_category("mkv", new_table);

        assert_eq!(result, "Video")
    }

    #[test]
    fn test_song() {
        let new_table = &get_pathways();

        let result = get_category("mp3", new_table);

        assert_eq!(result, "Song");
    }

    #[test]
    fn test_sheet() {
        let new_table = &get_pathways();

        let result = get_category("xlsx", new_table);

        assert_eq!(result, "SpreadSheet");
    }

    #[test]
    fn test_code() {
        let new_table = &get_pathways();

        let result = get_category("rs", new_table);

        assert_eq!(result, "SourceCode");
    }

    #[test]
    fn test_text() {
        let new_table = &get_pathways();

        let result = get_category("txt", new_table);

        assert_eq!(result, "Text");
    }

    #[test]
    fn test_present() {
        let new_table = &get_pathways();

        let result = get_category("pptx", new_table);

        assert_eq!(result, "Presentation");
    }

    #[test]
    fn test_execute() {
        let new_table = &get_pathways();

        let result = get_category("exe", new_table);

        assert_eq!(result, "Executable");
    }

    #[test]
    fn test_archives() {
        let new_table = &get_pathways();

        let result = get_category("rar", new_table);

        assert_eq!(result, "Archive");
    }

    #[test]
    fn test_hidden_file_with_front_dot() {
        let result = is_file_hidden(".gitignore");

        assert_eq!(result, true);
    }

    #[test]
    fn test_hidden_file_with_filename() {
        let result = is_file_hidden("notes.md");

        assert_eq!(result, false);
    }

    #[test]
    fn test_hidden_file_without_dot() {
        let result = is_file_hidden("README");

        assert_eq!(result, false);
    }

    #[test]
    fn test_hidden_file_with_just_dot() {
        let result = is_file_hidden(".");

        assert_eq!(result, true);
    }

    #[test]
    fn test_hidden_file_with_empty_file() {
        let result = is_file_hidden("");

        assert_eq!(result, false);
    }

    #[test]
    fn test_collided_file() {
        let result = build_candidate_name("notes", 1, ".md");

        assert_eq!(result, "notes(1).md");
    }

    #[test]
    fn test_collided_file_no_ext() {
        let result = build_candidate_name("README", 1, "");

        assert_eq!(result, "README(1)");
    }

    #[test]
    fn test_collided_larger_num() {
        let result = build_candidate_name("notes", 12, ".md");

        assert_eq!(result, "notes(12).md");
    }

    #[test]
    fn test_collided_file_with_collided_num() {
        let result = build_candidate_name("report(1)", 2, ".txt");

        assert_eq!(result, "report(2).txt");
    }

    #[test]
    fn test_remove_brackets_from_stem() {
        let result = help_remove_brackets("report(1)");

        assert_eq!(result, "report")
    }

    #[test]
    fn test_remove_brackets_no_brackets() {
        let result = help_remove_brackets("notes");

        assert_eq!(result, "notes")
    }

    #[test]
    fn test_remove_brackets_letter_brackets() {
        let result = help_remove_brackets("report(a)");

        assert_eq!(result, "report(a)")
    }

    #[test]
    fn test_remove_brackets_nothing_brackets() {
        let result = help_remove_brackets("report()");

        assert_eq!(result, "report()")
    }

    #[test]
    fn test_remove_brackets_not_at_end_brackets() {
        let result = help_remove_brackets("my(2)file");

        assert_eq!(result, "my(2)file")
    }

    #[test]
    fn test_stem_with_bracket_num() {
        let result = help_remove_brackets("(1)");

        assert_eq!(result, "(1)")
    }

    #[test]
    fn test_should_have_skipped_git() {
        let new_table = &get_pathways();

        let result = should_skip_this_folder(".git", new_table);

        assert_eq!(result, true)
    }

    #[test]
    fn test_should_have_skipped_document() {
        let new_table = &get_pathways();

        let result = should_skip_this_folder("Document", new_table);

        assert_eq!(result, true)
    }

    #[test]
    fn test_should_have_skipped_misc() {
        let new_table = &get_pathways();

        let result = should_skip_this_folder("Misc", new_table);

        assert_eq!(result, true)
    }

    #[test]
    fn test_should_not_have_skipped_projects() {
        let new_table = &get_pathways();

        let result = should_skip_this_folder("Projects", new_table);

        assert_eq!(result, false)
    }

    #[test]
    fn test_should_have_skipped_small_document() {
        let new_table = &get_pathways();

        let result = should_skip_this_folder("document", new_table);

        assert_eq!(result, true)
    }
}
