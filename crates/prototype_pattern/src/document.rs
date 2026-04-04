#[derive(Clone)]
struct Document {
    title: String,
    content: String,
    author: String,
    revision: u32,
}

impl Document {
    fn new(title: &str, content: &str, author: &str) -> Self {
        Document {
            title: title.to_string(),
            content: content.to_string(),
            author: author.to_string(),
            revision: 0,
        }
    }

    fn set_revision(&mut self, revision: u32) {
        self.revision = revision
    }
}

#[test]
fn test_doc() {
    let original_doc = Document::new(
        "Prototype pattern in rust",
        "This is a document about the prototype pattern",
        "Author A",
    );
    let mut cloned_doc = original_doc.clone();
    cloned_doc.set_revision(1);

    println!(
        "Original Document: {}(Revision: {})",
        original_doc.title, original_doc.revision
    );
    println!(
        "Cloned Document: {}(Revision: {})",
        cloned_doc.title, cloned_doc.revision
    );
}
