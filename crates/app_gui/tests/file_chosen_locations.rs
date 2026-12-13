#![allow(clippy::unwrap_used)]

use app_gui::roster::adapters::roster_presenter::ChosenLocationsStore;
use app_gui::roster::infrastructure::file_chosen_locations::FileChosenLocations;
use pretty_assertions::assert_eq;

#[test]
fn locations_saved_in_one_run_are_read_back_in_the_next() {
    let data_directory = tempfile::tempdir().unwrap();
    let locations = ["Centro".to_owned(), "São José".to_owned()];

    FileChosenLocations::under(data_directory.path())
        .save(&locations)
        .unwrap();

    assert_eq!(
        FileChosenLocations::under(data_directory.path()).load(),
        locations
    );
}

#[test]
fn without_a_file_that_can_be_read_no_locations_are_chosen() {
    let data_directory = tempfile::tempdir().unwrap();
    let store = FileChosenLocations::under(data_directory.path());
    assert_eq!(store.load(), Vec::<String>::new());

    store.save(&["Centro".to_owned()]).unwrap();
    for file in std::fs::read_dir(data_directory.path().join("sam_bridge")).unwrap() {
        std::fs::write(file.unwrap().path(), "not a list of locations").unwrap();
    }

    assert_eq!(store.load(), Vec::<String>::new());
}

#[test]
fn saving_where_nothing_can_be_written_fails() {
    let data_directory = tempfile::tempdir().unwrap();
    std::fs::write(data_directory.path().join("sam_bridge"), "a file").unwrap();

    let saved = FileChosenLocations::under(data_directory.path()).save(&[]);

    assert!(saved.is_err());
}
