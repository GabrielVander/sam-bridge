use lib_authentication::{Credential, Email, Password};

#[test]
fn printing_a_credential_never_shows_the_password() {
    let credential = Credential::new(
        Email::new("someone@example.com".to_owned()),
        Password::new("hunter2".to_owned()),
    );

    let printed = format!("{credential:?}");

    assert!(printed.contains("someone@example.com"), "got: {printed}");
    assert!(!printed.contains("hunter2"), "got: {printed}");
}
