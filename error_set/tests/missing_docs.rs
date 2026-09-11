#![deny(missing_docs)]

//! Regression coverage for documentation on generated source fields.

use error_set::error_set;

error_set! {
    /// A public error whose source variant also carries context.
    pub DocumentedError := {
        /// Reading the named resource failed.
        #[display("could not read {resource}: {}", source)]
        Read(std::io::Error) {
            /// Resource that could not be read.
            resource: &'static str,
        },
    }
}

/// Public source variants compile when missing documentation is denied.
#[test]
fn public_source_variant_has_documented_fields() {
    let error = DocumentedError::Read {
        source: std::io::Error::other("unavailable"),
        resource: "document",
    };
    assert_eq!(error.to_string(), "could not read document: unavailable");
}
