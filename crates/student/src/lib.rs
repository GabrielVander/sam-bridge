mod evaluation_form;
mod lessons;
mod musician;
mod roster;

pub mod adapters {
    pub mod gateways {
        pub use crate::evaluation_form::adapters::gateways::*;
    }
}

pub mod application {
    pub mod gateways {
        pub use crate::evaluation_form::application::gateways::*;
        pub use crate::lessons::application::gateways::*;
        pub use crate::roster::application::gateways::*;
        pub use shared_kernel::failure_kind::FailureKind;
    }

    pub mod use_cases {
        pub use crate::evaluation_form::application::use_cases::*;
        pub use crate::lessons::application::use_cases::*;
        pub use crate::roster::application::use_cases::*;
    }
}

pub mod domain {
    pub mod entities {
        pub use crate::evaluation_form::domain::entities::*;
        pub use crate::lessons::domain::entities::*;
        pub use crate::musician::domain::entities::*;
        pub use crate::roster::domain::entities::*;
    }

    pub mod services {
        pub use crate::lessons::domain::services::*;
    }
}
