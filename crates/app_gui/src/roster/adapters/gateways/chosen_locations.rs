use std::io;

/// Where the locations chosen last are kept between runs of the app.
pub trait ChosenLocationsGateway: Send + Sync {
    fn load(&self) -> Vec<String>;

    fn save(&self, locations: &[String]) -> io::Result<()>;
}
