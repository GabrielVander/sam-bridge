use std::iter::once;

use lopdf::content::{Content, Operation};
use lopdf::{Dictionary, Document, Object, ObjectId, Stream, dictionary};

use super::text_drawing::{BOLD_FONT_RESOURCE_NAME, FONT_RESOURCE_NAME};

pub fn overlay_page(
    document: &mut Document,
    page_number: u32,
    content: &Content<Vec<Operation>>,
) -> Result<(), lopdf::Error> {
    let page: ObjectId = *document
        .get_pages()
        .get(&page_number)
        .ok_or(lopdf::Error::PageNumberNotFound(page_number))?;

    add_fonts(document, page)?;
    isolate_existing_content(document, page)?;
    document.add_page_contents(page, content.encode()?)
}

fn add_fonts(document: &mut Document, page: ObjectId) -> Result<(), lopdf::Error> {
    let regular: ObjectId = add_font(document, "Helvetica");
    let bold: ObjectId = add_font(document, "Helvetica-Bold");
    let resources: &Dictionary = document.get_or_create_resources(page)?.as_dict()?;
    let fonts: ObjectId = resources.get(b"Font")?.as_reference()?;
    let fonts: &mut Dictionary = document.get_dictionary_mut(fonts)?;

    fonts.set(FONT_RESOURCE_NAME, regular);
    fonts.set(BOLD_FONT_RESOURCE_NAME, bold);
    Ok(())
}

fn add_font(document: &mut Document, base_font: &str) -> ObjectId {
    document.add_object(dictionary! {
        "Type" => "Font",
        "Subtype" => "Type1",
        "BaseFont" => base_font,
        "Encoding" => "WinAnsiEncoding",
    })
}

// The template may leave a transformed graphics state behind, which would displace the overlay.
fn isolate_existing_content(document: &mut Document, page: ObjectId) -> Result<(), lopdf::Error> {
    let existing: Vec<ObjectId> = document.get_page_contents(page);
    let save_state: ObjectId = add_content_stream(document, b"q");
    let restore_state: ObjectId = add_content_stream(document, b"Q");
    let contents: Vec<Object> = once(save_state)
        .chain(existing)
        .chain(once(restore_state))
        .map(Object::Reference)
        .collect();

    document.get_dictionary_mut(page)?.set("Contents", contents);
    Ok(())
}

fn add_content_stream(document: &mut Document, content: &[u8]) -> ObjectId {
    document.add_object(Stream::new(Dictionary::new(), content.to_vec()))
}
