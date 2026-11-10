use std::vec::IntoIter;

use crate::portal::pages::dom::{
    descendants_with_tag, find_descendant, find_descendant_with_id, optional_cell, row_id,
    table_rows,
};

pub fn parse_msa_lessons_body(body: &str) -> Vec<MsaLesson> {
    let document: scraper::Html = scraper::Html::parse_document(body);

    find_descendant_with_id(document.root_element(), "div", "msa")
        .and_then(|section| find_descendant(section, "table"))
        .map_or_default(|table| table_rows(table).into_iter().map(parse_row).collect())
}

#[derive(Debug, PartialEq, Eq, Clone, Default)]
pub struct MsaLesson {
    pub id: Option<String>,
    pub date: Option<String>,
    pub phases: Option<String>,
    pub pages: Option<String>,
    pub lessons: Option<String>,
    pub clefs: Option<String>,
    pub description: Option<String>,
    pub authorizer: Option<String>,
}

fn parse_row(row: scraper::ElementRef) -> MsaLesson {
    let mut cells: IntoIter<scraper::ElementRef<'_>> = descendants_with_tag(row, "td").into_iter();

    MsaLesson {
        id: row_id(row, "msa_"),
        date: optional_cell(&mut cells),
        phases: optional_cell(&mut cells),
        pages: optional_cell(&mut cells),
        lessons: optional_cell(&mut cells),
        clefs: optional_cell(&mut cells),
        description: optional_cell(&mut cells),
        authorizer: optional_cell(&mut cells),
    }
}
