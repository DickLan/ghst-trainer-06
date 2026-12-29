//! User-defined menu order. Keep this file independent of bindings and toggles
//! so old trainer versions can still read their settings.
use crate::model::Page;
use std::collections::BTreeMap;
use std::path::Path;

const MAGIC: &str = "[ghst-order-v1]";

#[derive(Default)]
pub(crate) struct Order(BTreeMap<String, Vec<String>>);

fn page_key(page: &Page) -> String {
    // A category child and its index may share a title (e.g. motorcycles).
    // Appended pages can change index when the custom model list changes.
    // R3 stored all weapon rows under page:武器. Use that key while
    // grouping raw rows (including late additions), but never overwrite
    // it when saving the R4 index. Its category links are not headers.
    if page.title == "武器"
        && !page.items.iter().any(|i| i.header && crate::desk::weapon_group(i.id))
    {
        return format!("groups:{}", page.title);
    }
    let folder = page
        .items
        .first()
        .is_some_and(|i| crate::desk::vehicle_group(i.id));
    format!("{}:{}", if folder { "groups" } else { "page" }, page.title)
}

impl Order {
    pub fn read(settings: &Path) -> std::io::Result<Self> {
        let path = settings.with_file_name("ghst-order.ini");
        let text = match std::fs::read_to_string(path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Self::default()),
            other => other?,
        };
        let mut lines = text.lines();
        if lines.next() != Some(MAGIC) {
            return Err(std::io::ErrorKind::InvalidData.into());
        }
        let mut out = Self::default();
        for line in lines {
            if let Some((name, ids)) = line.split_once('\t') {
                out.0.insert(
                    name.to_owned(),
                    ids.split('\t').map(str::to_owned).collect(),
                );
            }
        }
        Ok(out)
    }

    pub fn apply(&self, pages: &mut [Page]) {
        for page in pages {
            let Some(ids) = self.0.get(&page_key(page)) else {
                continue;
            };
            let rank: BTreeMap<_, _> = ids
                .iter()
                .enumerate()
                .map(|(i, id)| (id.as_str(), i))
                .collect();
            // Only order real rows in their original section. Removed rows cannot
            // reappear; new ones follow saved rows in their original order.
            for group in page.items.split_mut(|row| row.header) {
                group.sort_by_key(|row| rank.get(row.id).copied().unwrap_or(usize::MAX));
            }
        }
    }

    pub fn save_page(&mut self, settings: &Path, page: &Page) -> std::io::Result<()> {
        let key = page_key(page);
        let ids: Vec<String> = page
            .items
            .iter()
            .filter(|i| !i.header)
            .map(|i| i.id.to_owned())
            .collect();
        let mut text = format!("{MAGIC}\n");
        for (name, rows) in self
            .0
            .iter()
            .filter(|(name, _)| **name != key)
            .chain(std::iter::once((&key, &ids)))
        {
            text.push_str(name);
            for id in rows {
                text.push('\t');
                text.push_str(id);
            }
            text.push('\n');
        }
        crate::live::write_settings(&settings.with_file_name("ghst-order.ini"), &text)?;
        self.0.insert(key, ids);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Item,Kind};
    #[test]
    fn saved_ids_cannot_create_rows_or_cross_headers() {
        let row = |name| Item::new(name, name, "", Kind::Action);
        let mut page = Page {
            title: "sample", tab: false, searchable: false,
            items: vec![row("new"), row("a"), row("b"), Item::header("h","group"), row("c"), row("d")],
        };
        let mut order = Order::default();
        order.0.insert(page_key(&page), ["d","missing","b","b","a","c"].map(str::to_owned).to_vec());
        order.apply(std::slice::from_mut(&mut page));
        assert_eq!(page.items.iter().map(|i|i.id).collect::<Vec<_>>(), ["b","a","new","h","d","c"]);
    }
}
