use typst::foundations::Bytes;

const TEST_REQUEST: &str = include_str!("../../../../assets/test_request.typ");
const LOGO: &[u8] = include_bytes!("../../../../assets/logo.png");

/// A Typst form and the files it reads, each at its absolute virtual path.
/// The request reaches the form as `sys.inputs`.
pub struct FormTemplate {
    pub(crate) source: String,
    pub(crate) files: Vec<(String, Bytes)>,
}

impl FormTemplate {
    /// The "Pedido de Teste para Músico" form.
    #[must_use]
    pub fn test_request() -> Self {
        Self::new(TEST_REQUEST).with_file("/logo.png", LOGO.to_vec())
    }

    #[must_use]
    pub fn new(source: impl Into<String>) -> Self {
        Self {
            source: source.into(),
            files: Vec::new(),
        }
    }

    #[must_use]
    pub fn with_file(mut self, path: impl Into<String>, bytes: Vec<u8>) -> Self {
        self.files.push((path.into(), Bytes::new(bytes)));
        self
    }
}
