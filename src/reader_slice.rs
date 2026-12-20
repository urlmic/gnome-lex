// SPDX-License-Identifier: LGPL-3.0-or-later
//! Narrow reader operations for the two portable UI experiments.
use crate::{
    db::Database,
    model::{text::flatten_blocks, Annotation, AnnotationKind},
    refs::{find_references, LawRef},
};
use serde::Serialize;

type Result<T> = std::result::Result<T, String>;

fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Clone, Debug, Serialize)]
pub struct Link {
    pub label: String,
    pub target_id: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Page {
    pub id: i64,
    pub title: String,
    pub blocks: Vec<String>,
    pub links: Vec<Link>,
    pub annotations: Vec<Annotation>,
}

pub fn bgb_norm(db: &Database, enbez: &str) -> Result<Page> {
    let law = db
        .law_by_slug("bgb")
        .map_err(error)?
        .ok_or("BGB not imported")?;
    let id = db
        .norm_id_by_enbez(law.id, enbez)
        .map_err(error)?
        .ok_or("Norm not found")?;
    page(db, id)
}

pub fn page(db: &Database, id: i64) -> Result<Page> {
    let norm = db.norm(id).map_err(error)?.ok_or("Norm not found")?;
    let law = db
        .law_by_id(norm.info.law_id)
        .map_err(error)?
        .ok_or("Law not found")?;
    let enbez = norm.info.enbez.as_deref().ok_or("Missing norm label")?;
    let flat = flatten_blocks(&norm.blocks);
    let blocks = norm
        .blocks
        .iter()
        .map(|b| {
            flatten_blocks(std::slice::from_ref(b))
                .text()
                .trim_end_matches('\n')
                .to_owned()
        })
        .collect();
    let mut links = Vec::new();
    for reference in find_references(&flat.text(), &law.jurabk) {
        let target = reference.target;
        let law_id = match &target.law {
            LawRef::Same => Some(law.id),
            LawRef::Abbrev(a) => db.law_by_abbrev(a).map_err(error)?.map(|l| l.id),
            LawRef::Unknown => None,
        };
        let Some(law_id) = law_id else { continue };
        for candidate in target.enbez_candidates() {
            if let Some(target_id) = db.norm_id_by_enbez(law_id, &candidate).map_err(error)? {
                links.push(Link {
                    label: target.label(),
                    target_id,
                });
                break;
            }
        }
    }
    Ok(Page {
        id,
        title: norm.info.display_name(),
        blocks,
        links,
        annotations: db.annotations_for_norm(&law.slug, enbez).map_err(error)?,
    })
}

/// Translate a UTF-16 boundary to the Unicode scalar offset used by GTK/SQLite.
/// Reject a boundary inside a surrogate pair instead of silently shifting it.
fn scalar_offset(text: &str, utf16: usize) -> Result<usize> {
    let mut units = 0;
    for (i, ch) in text.chars().enumerate() {
        if units == utf16 {
            return Ok(i);
        }
        units += ch.len_utf16();
        if units > utf16 {
            return Err("Selection splits a character".into());
        }
    }
    if units == utf16 {
        Ok(text.chars().count())
    } else {
        Err("Selection out of bounds".into())
    }
}

/// Selection is within one displayed block; the quote is derived from the
/// current stored norm, not accepted from UI input. One-based block index.
pub fn highlight(
    db: &Database,
    id: i64,
    paragraph: usize,
    start16: usize,
    end16: usize,
    displayed: &str,
) -> Result<Page> {
    let norm = db.norm(id).map_err(error)?.ok_or("Norm not found")?;
    let law = db
        .law_by_id(norm.info.law_id)
        .map_err(error)?
        .ok_or("Law not found")?;
    let block = norm
        .blocks
        .get(paragraph.checked_sub(1).ok_or("Invalid paragraph")?)
        .ok_or("Invalid paragraph")?;
    let flat = flatten_blocks(std::slice::from_ref(block)).text();
    let text = flat.trim_end_matches('\n');
    if text != displayed {
        return Err("Norm changed; reload before annotating".into());
    }
    let start = scalar_offset(text, start16)?;
    let end = scalar_offset(text, end16)?;
    if start >= end {
        return Err("Select nonempty text".into());
    }
    let quote = text.chars().skip(start).take(end - start).collect();
    let now = Annotation::now();
    db.insert_annotation(&Annotation {
        id: 0,
        law: law.slug,
        norm: norm.info.enbez.ok_or("Missing norm label")?,
        paragraph: paragraph as i64,
        start: start as i64,
        end: end as i64,
        quote,
        kind: AnnotationKind::Highlight,
        color: Some("yellow".into()),
        note: None,
        target: None,
        created: now.clone(),
        modified: now,
        orphaned: false,
    })
    .map_err(error)?;
    page(db, id)
}
