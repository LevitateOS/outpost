use std::{collections::BTreeMap, fmt};

use crate::SecretBytes;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthenticatedIdentity {
    pub username: String,
    pub uid: u32,
    pub gid: u32,
    pub home: String,
    pub shell: String,
    pub environment: BTreeMap<String, String>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AuthenticationError {
    Denied,
    AccountUnavailable,
    SessionUnavailable,
    System,
}

impl fmt::Display for AuthenticationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        // Deliberately generic: greeter-visible errors must not reveal whether
        // an account exists or which PAM phase rejected it.
        formatter.write_str("login could not be completed")
    }
}

impl std::error::Error for AuthenticationError {}

pub trait ManagedLogin {
    fn identity(&self) -> &AuthenticatedIdentity;
    fn open(&mut self) -> Result<(), AuthenticationError>;
    fn close(&mut self) -> Result<(), AuthenticationError>;
}

pub trait AuthenticationBackend {
    type Login: ManagedLogin;

    fn authenticate(
        &mut self,
        username: &str,
        password: &SecretBytes,
    ) -> Result<Self::Login, AuthenticationError>;
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, rc::Rc};

    use super::*;

    struct FakeBackend {
        expected_password: Vec<u8>,
        closed: Rc<Cell<bool>>,
    }

    struct FakeLogin {
        identity: AuthenticatedIdentity,
        closed: Rc<Cell<bool>>,
    }

    impl ManagedLogin for FakeLogin {
        fn identity(&self) -> &AuthenticatedIdentity {
            &self.identity
        }

        fn open(&mut self) -> Result<(), AuthenticationError> {
            Ok(())
        }

        fn close(&mut self) -> Result<(), AuthenticationError> {
            self.closed.set(true);
            Ok(())
        }
    }

    impl AuthenticationBackend for FakeBackend {
        type Login = FakeLogin;

        fn authenticate(
            &mut self,
            username: &str,
            password: &SecretBytes,
        ) -> Result<Self::Login, AuthenticationError> {
            if username != "alice" || password.expose() != self.expected_password {
                return Err(AuthenticationError::Denied);
            }
            Ok(FakeLogin {
                identity: AuthenticatedIdentity {
                    username: username.to_owned(),
                    uid: 1001,
                    gid: 1001,
                    home: "/home/alice".to_owned(),
                    shell: "/bin/bash".to_owned(),
                    environment: BTreeMap::from([(
                        "XDG_SESSION_TYPE".to_owned(),
                        "wayland".to_owned(),
                    )]),
                },
                closed: Rc::clone(&self.closed),
            })
        }
    }

    #[test]
    fn backend_opens_an_owned_login_and_requires_explicit_close() {
        let mut backend = FakeBackend {
            expected_password: b"secret".to_vec(),
            closed: Rc::new(Cell::new(false)),
        };
        let secret = SecretBytes::new(b"secret".to_vec()).unwrap();
        let mut login = backend.authenticate("alice", &secret).unwrap();
        assert_eq!(login.identity().uid, 1001);
        assert_eq!(login.identity().home, "/home/alice");
        login.open().unwrap();
        login.close().unwrap();
        assert!(backend.closed.get());
    }

    #[test]
    fn every_backend_denial_has_the_same_user_visible_message() {
        let errors = [
            AuthenticationError::Denied,
            AuthenticationError::AccountUnavailable,
            AuthenticationError::SessionUnavailable,
            AuthenticationError::System,
        ];
        assert!(
            errors
                .iter()
                .all(|error| error.to_string() == errors[0].to_string())
        );
    }
}
