//! A decoded map has no insertion order. Exercise the production import
//! checks independently of the ledger builder's checks on one batch.
use super::*;
use frr_net::ledger::{AuditFault, audit};

#[test]
fn checked_import_checks_history_and_accepts_shared_predecessors() {
    let mut book = Ledger::empty(hash(b"shared supersession"));
    let evidence = Evidence {
        instruments: &BTreeMap::new(),
        lags: &BTreeMap::new(),
    };
    let head = claim(1, 7, "holder", 0);
    let mut left = claim(2, 7, "holder", 1);
    let mut right = claim(3, 7, "holder", 2);
    left.supersedes = Some(head.id);
    right.supersedes = Some(head.id);
    book.admit(vec![head, left, right], evidence).unwrap();
    let bytes = book.canonical_bytes();
    let decoded = Ledger::from_bytes(&bytes).unwrap();
    assert_eq!(audit(&decoded, evidence), Ok(()));
    let corrupt = |tag, change: fn(&mut NetClaim)| {
        let mut bad = decoded.clone();
        change(bad.claims_map_mut().get_mut(&id(tag)).unwrap());
        let restored = Ledger::from_bytes(&bad.canonical_bytes()).unwrap();
        assert_eq!(bad, restored);
        audit(&restored, evidence).unwrap_err()
    };
    assert_eq!(
        corrupt(2, |c| c.id = id(3)),
        AuditFault::Identity {
            key: id(2),
            claim: id(3)
        }
    );
    assert_eq!(
        corrupt(3, |c| c.supersedes = Some(id(99))),
        AuditFault::Orphan {
            claim: id(3),
            supersedes: id(99)
        }
    );
    assert!(matches!(
        corrupt(1, |c| c.supersedes = Some(id(2))),
        AuditFault::Cycle(_)
    ));
    assert_eq!(
        corrupt(2, |c| c.supersedes = Some(id(2))),
        AuditFault::Cycle(id(2))
    );
    assert_eq!(
        corrupt(1, |c| c.time.valid.window = ValidWindow::new(
            TimeBound::Open,
            TimeBound::Exact(UtcMillis::new(T0))
        )
        .unwrap()),
        AuditFault::ClaimTime {
            claim: id(1),
            fault: ValidFault::Unknown(Endpoint::End)
        }
    );
    assert_eq!(decoded.canonical_bytes(), bytes);
    eprintln!(
        "accepted two legitimate corrections, rejected alias, missing prior, cyclic and invalid superseded data after decoding"
    );
}

#[test]
fn mismatched_key_does_not_shadow_a_record_or_leak_across_a_cut() {
    let mut ledger = Ledger::empty(hash(b"cut consistency"));
    let first = claim(1, 7, "holder", 1);
    let mut later = claim(2, 7, "holder", 2);
    later.supersedes = Some(first.id);
    ledger
        .admit(
            vec![first.clone(), later],
            Evidence {
                instruments: &BTreeMap::new(),
                lags: &BTreeMap::new(),
            },
        )
        .unwrap();
    ledger.claims_map_mut().get_mut(&id(2)).unwrap().id = id(1);
    assert_eq!(ledger.current(&twin_record(1)).unwrap(), vec![&first]);
    assert_eq!(ledger.current(&twin_record(2)), Err(ReadFault::Identity));
    eprintln!("an ineligible later alias cannot change history or shadow an eligible row");
}

#[test]
fn checked_import_walks_a_deep_history_without_recursion() {
    // Follow one long chain from the first sorted key, back through every
    // other row. Insert oldest first, opposite to the canonical key order.
    const N: u32 = 8192;
    let mut ids: Vec<_> = (0..N)
        .map(|n| ClaimId::from_digest(hash(&n.to_be_bytes())))
        .collect();
    ids.sort_unstable();
    let mut batch = Vec::new();
    let mut prior = None;
    for &key in ids.iter().rev() {
        let mut row = claim(1, 7, "holder", 0);
        row.id = key;
        row.supersedes = prior;
        prior = Some(key);
        batch.push(row);
    }
    let mut ledger = Ledger::empty(hash(b"long history"));
    let evidence = Evidence {
        instruments: &BTreeMap::new(),
        lags: &BTreeMap::new(),
    };
    ledger.admit(batch, evidence).unwrap();
    assert_eq!(audit(&ledger, evidence), Ok(()));
    ledger
        .claims_map_mut()
        .get_mut(ids.last().unwrap())
        .unwrap()
        .supersedes = Some(ids[0]);
    assert_eq!(audit(&ledger, evidence), Err(AuditFault::Cycle(ids[0])));
    eprintln!("all {N} corrections rechecked including the oldest backlink");
}
