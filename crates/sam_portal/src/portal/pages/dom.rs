pub fn find_descendant<'a>(
    root: scraper::ElementRef<'a>,
    tag: &str,
) -> Option<scraper::ElementRef<'a>> {
    root.descendent_elements()
        .find(|element| element.value().name() == tag)
}

pub fn find_descendant_with_id<'a>(
    root: scraper::ElementRef<'a>,
    tag: &str,
    id: &str,
) -> Option<scraper::ElementRef<'a>> {
    root.descendent_elements()
        .find(|element| element.value().name() == tag && element.value().id() == Some(id))
}

pub fn descendants_with_tag<'a>(
    root: scraper::ElementRef<'a>,
    tag: &str,
) -> Vec<scraper::ElementRef<'a>> {
    root.descendent_elements()
        .filter(|element| element.value().name() == tag)
        .collect()
}

pub fn table_rows(table: scraper::ElementRef<'_>) -> Vec<scraper::ElementRef<'_>> {
    find_descendant(table, "tbody").map_or_default(|body| descendants_with_tag(body, "tr"))
}

pub fn row_id(row: scraper::ElementRef<'_>, prefix: &str) -> Option<String> {
    row.value()
        .attr("id")
        .and_then(|value| value.strip_prefix(prefix))
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

pub fn optional_cell<'a>(
    cells: &mut impl Iterator<Item = scraper::ElementRef<'a>>,
) -> Option<String> {
    cells
        .next()
        .map(text_content)
        .filter(|text| !text.is_empty())
}

pub fn text_content(element: scraper::ElementRef<'_>) -> String {
    element
        .text()
        .collect::<Vec<&str>>()
        .join(" ")
        .trim()
        .to_owned()
}
