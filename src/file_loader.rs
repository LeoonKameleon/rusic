use std::fs::File;
use rfd::FileDialog;

pub fn load_file() -> (File, String) {
    let path = FileDialog::new()
        .add_filter("Audio files", &["wav", "mp3", "ogg", "flac"])
        .add_filter("WAV", &["wav"])
        .add_filter("MP3", &["mp3"])
        .add_filter("OGG", &["ogg"])
        .add_filter("FLAC", &["flac"])
        .set_directory("/")
        .pick_file()
        .unwrap();

    let name = path.file_name().unwrap().to_str().unwrap().to_owned();

    (File::open(path).expect("File not found."), name)
}