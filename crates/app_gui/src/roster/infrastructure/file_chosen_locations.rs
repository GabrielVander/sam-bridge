use std::path::{Path, PathBuf};
use std::{fs, io};

use crate::roster::adapters::roster_presenter::ChosenLocationsStore;

const APP_DIRECTORY: &str = "sam_bridge";
const LOCATIONS_FILE: &str = "chosen_locations.json";
const TEMPORARY_FILE: &str = ".chosen_locations.json.temporary";

pub struct FileChosenLocations {
    directory: PathBuf,
}

impl FileChosenLocations {
    #[must_use]
    pub fn under(base_directory: &Path) -> Self {
        Self {
            directory: base_directory.join(APP_DIRECTORY),
        }
    }
}

impl ChosenLocationsStore for FileChosenLocations {
    fn load(&self) -> Vec<String> {
        let file = fs::read(self.directory.join(LOCATIONS_FILE)).unwrap_or_default();

        serde_json::from_slice(&file).unwrap_or_default()
    }

    // Renaming replaces the file at once, so a crash never leaves half of it behind.
    fn save(&self, locations: &[String]) -> io::Result<()> {
        let temporary_file: PathBuf = self.directory.join(TEMPORARY_FILE);

        fs::create_dir_all(&self.directory)?;
        fs::write(&temporary_file, serde_json::to_vec(locations)?)?;
        fs::rename(temporary_file, self.directory.join(LOCATIONS_FILE))
    }
}
