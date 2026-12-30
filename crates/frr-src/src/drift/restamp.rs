use super::*;
use frr_core::time::CivilDate;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RestampView {
    /// The latest revision stamp.
    pub revised: CivilDate,
    /// A row-order-independent digest of every row with the stamp column removed.
    pub content: ContentHash,
}

pub fn view(rows: &[Row], stamp: &str) -> Result<RestampView, String> {
    let mut revised = None;
    let mut encoded = Vec::with_capacity(rows.len());
    for r in rows {
        let cell = r
            .get(stamp)
            .ok_or_else(|| format!("stamp column `{stamp}` is absent"))?;
        let d = civil_date(cell)?;
        revised = revised.max(Some(d));
        let cells: Vec<(&String, &String)> =
            r.iter().filter(|(k, _)| k.as_str() != stamp).collect();
        let mut e = Enc(Vec::new());
        e.seq(cells.into_iter(), |e, (k, v)| {
            e.str(k);
            e.str(v);
        });
        encoded.push(e.0);
    }
    encoded.sort();
    let mut e = Enc(Vec::new());
    e.str("frr.src.restamp_content.v1");
    e.seq(encoded.iter(), |e, row| e.bytes(row));
    Ok(RestampView {
        revised: revised.ok_or("no rows")?,
        content: ContentHash::hash(&e.0),
    })
}

pub fn check(candidate: &RestampView, last: Option<&Admitted<RestampView>>) -> DriftCheck {
    let Some(last) = last else {
        return no_reference();
    };
    if candidate.revised > last.view.revised && candidate.content == last.view.content {
        return DriftCheck::StaleUnchanged;
    }
    let changed = u64::from(candidate.content != last.view.content);
    DriftCheck::Clear {
        stat: stat(
            DriftValue::Count(changed),
            DriftValue::Count(0),
            Some(last.admission),
        ),
    }
}
