use authentication::domain::entities::{Credential, Email, Password};

#[test]
fn debug_output_never_shows_the_password() {
    let credential: Credential = Credential::new(
        Email::new("someone@example.com".to_owned()),
        Password::new("hunter2-secret".to_owned()),
    );

    let printed: String = format!("{credential:?}");

    assert!(printed.contains("someone@example.com"), "got: {printed}");
    assert!(!printed.contains("hunter2-secret"), "got: {printed}");
}

#[test]
fn a_credential_gives_back_the_email_it_was_made_with() {
    let credential: Credential = Credential::new(
        Email::new("someone@example.com".to_owned()),
        Password::new("hunter2".to_owned()),
    );

    assert_eq!(credential.email().as_str(), "someone@example.com");
}

#[test]
fn a_credential_gives_back_the_password_it_was_made_with() {
    let credential: Credential = Credential::new(
        Email::new("someone@example.com".to_owned()),
        Password::new("hunter2".to_owned()),
    );

    assert_eq!(credential.password().as_str(), "hunter2");
}
