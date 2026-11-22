use std::vec::IntoIter;

use crate::portal::adapters::sam_pages::MethodLesson;
use crate::portal::infrastructure::pages::dom::{
    descendants_with_tag, find_descendant_with_id, optional_cell, row_id, table_rows,
};

pub fn parse_method_lessons_body(body: &str) -> Vec<MethodLesson> {
    let document: scraper::Html = scraper::Html::parse_document(body);

    find_descendant_with_id(document.root_element(), "table", "datatable3")
        .map_or_default(|table| table_rows(table).into_iter().map(parse_row).collect())
}

fn parse_row(row: scraper::ElementRef) -> MethodLesson {
    let mut cells: IntoIter<scraper::ElementRef<'_>> = descendants_with_tag(row, "td").into_iter();

    MethodLesson {
        id: row_id(row, "mtd_"),
        pages: optional_cell(&mut cells),
        lesson: optional_cell(&mut cells),
        method: optional_cell(&mut cells),
        date: optional_cell(&mut cells),
        authorizer: optional_cell(&mut cells),
        registration_date: optional_cell(&mut cells),
        observations: optional_cell(&mut cells),
    }
}
