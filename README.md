# FILE ORGANIZER

This is a command-line tool that sorts files in a folder into category folders by extension.

## WHAT IT DOES
It sorts files into category folders by extension, goes into subfolders and organizes each one where it is. 

If a file with the same name is already there, the new one gets a numbered name. For example, `notes.md` becomes `notes(1).md`.

## SAFETY
- **WARNING: Try the real run on a copy first**
- Run with `--dry-run` first. It prints what would be moved and created, and changes nothing on disk.
- Name collisions get a numbered name so that an existing file doesn't get replaced.
- Files whose names start with a dot are treated as hidden. They are left alone and counted as skipped. 
- Hidden folders and links are never entered. 
- Category folders are never entered, so the tool doesn't reorganize its own output. This includes a folder you made yourself that happens to share a category's name. 

## BUILD AND RUN

### BUILD
```
cargo build --release
```

The program is created at `target\release\file-organizer.exe`.

### USAGE
```
file-organizer [--dry-run] <folder>
```

The square brackets mean the option is optional. The angle brackets mean you fill in your own value, here the path of the folder to organize.

### EXAMPLES
Replace the path with the folder you want to organize.

Dry run, which only prints what would happen:

```
target\release\file-organizer.exe --dry-run C:\Users\you\Downloads\copy-of-test-folder
```

Real run:
```
target\release\file-organizer.exe  C:\Users\you\Downloads\copy-of-test-folder
```

### RUNNING FROM THE SOURCE
If you have the source code, `cargo run` does the same thing:

```
cargo run -- --dry-run C:\Users\you\Downloads\copy-of-test-folder
```

The `--` separates cargo's own options from the program's.

### EXIT STATUS
The program exits with status 1 if any file failed, and 0 otherwise. It also exits with 1 if no folder is given or the path isn't a folder.



## CATEGORIES
Below are the categories with their corresponding extensions:
- Document - pdf, docx, doc
- SpreadSheet - xls, xlsx, csv
- Text - txt, rtf
- Song - mp3, wav
- Video - mkv, mp4
- Presentation - pptx, key
- Executable - exe, bat
- SourceCode - rs, py
- Archive - rar, zip
- Picture -  jpeg, jpg, png
- Misc - Everything else including files with no extension

NOTE: The extensions are matched ignoring case, so `PNG` counts as `png`.

## TESTS
Use `cargo test`. It runs 32 tests covering the category lookup, the name builder, the hidden-file check, and the folder skip rule.

## LIMITATIONS 
- Hidden files are files whose names start with a dot. The Windows hidden attribute isn't checked.
- A real folder named like a category, such as `Document`, is never entered.
- A dry run can't foresee problems such as permission errors or a file locked by another program.
- It has only been tested on Windows.