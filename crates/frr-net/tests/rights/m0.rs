//! PO-NET-15 and F-LIN-4. A reporting mark, a related legal party and
//! the actual holder of a right are three different pieces of evidence.
use super::*;

fn alias(book: &mut Parties, source: &ReleaseId, party: PartyId, name: &str, claim: u8) {
    let item = MarkAlias {
        mark: mark(name),
        party,
        time: clock(source.clone(), 0, 100, 2),
        evidence: id(claim),
    };
    book.alias(
        source.clone(),
        MarkAlias::from_bytes(&item.canonical_bytes()).unwrap(),
    )
    .unwrap();
}

#[test]
fn flin4_two_parties_two_rights() {
    let mut book = Parties::default();
    let parent = book.control(decision("F-LIN-4 parent", 1)).unwrap();
    let child = book.control(decision("F-LIN-4 subsidiary", 2)).unwrap();
    assert_ne!(parent, child);
    let link = decision("F-LIN-4 relationship", 3).observation;
    book.relate(parent, PartyRelation::ParentOf(child), &link)
        .unwrap();
    book.relate(child, PartyRelation::SubsidiaryOf(parent), &link)
        .unwrap();
    let src = release("SRC-NA-001", 4);
    let known = knowledge(2);
    let evidence = FixtureEvidence::new();
    let cut = Cut::record(&known, When::At(instant(50)), &evidence).unwrap();
    alias(&mut book, &src, parent, "AB", 5);
    alias(&mut book, &src, child, "BC", 6);
    let a = way(1, 1, 2, 1_000_000);
    let b = way(2, 2, 3, 1_000_000);
    let mut first = arc(1, "US-IA", "1");
    first.owner_candidates = vec!["AB".into()];
    let mut second = arc(2, "US-IA", "1");
    second.from_node = first.to_node;
    second.owner_candidates.clear();
    second.trackage_rights = vec!["BC".into()];
    let time = clock(src.clone(), 0, 100, 2);
    let mut observed = Candidates::default();
    observed
        .observe(&book, cut, &first, a, &time, id(7))
        .unwrap();
    observed
        .observe(&book, cut, &second, b, &time, id(8))
        .unwrap();
    assert!(observed.unresolved.is_empty());
    let mut reg = Register::default();
    for g in observed.rights {
        reg.grant(g).unwrap();
    }
    // A later shared alias can make a new resolution ambiguous. It must
    // never move an existing grant or turn either candidate into authority.
    alias(&mut book, &src, child, "AB", 9);
    assert_eq!(
        book.resolve(&src, &mark("AB"), cut).resolution,
        Resolution::Conflicted
    );
    assert_eq!(
        book.resolve(&src, &mark("BC"), cut).resolution,
        Resolution::Known(child)
    );
    let mut seen = BTreeSet::new();
    for grant in reg.rights() {
        let right = Right::from_bytes(&grant.right.canonical_bytes()).unwrap();
        assert_eq!(right, grant.right);
        assert!(seen.insert(right.holder));
        assert!(grant.operator().is_none());
        if right.holder == parent {
            assert!(matches!(right.kind, RightKind::Role(RoleSet::AnyOf(_))));
            assert_eq!(right.scope, [a]);
            assert_eq!(grant.evidence, id(7));
        } else {
            assert_eq!(right.holder, child);
            assert!(matches!(
                right.kind,
                RightKind::TrackageRights {
                    scope: TrScope::Unspecified
                }
            ));
            assert_eq!(right.scope, [b]);
            assert_eq!(grant.evidence, id(8));
        }
    }
    assert_eq!(seen, BTreeSet::from([parent, child]));
    assert_eq!(reg.rights().count(), 2);
    eprintln!(
        "F-LIN-4 synthetic adjacent spans, two holders {seen:?}, two rights, zero operating grants"
    );
}

#[test]
fn po_net15_party_relation_property() {
    let src = release("SRC-NA-001", 3);
    let other = release("SRC-NA-001", 4);
    let knowledge = knowledge(2);
    let evidence = FixtureEvidence::new();
    let cut = Cut::record(&knowledge, When::At(instant(50)), &evidence).unwrap();
    let mut counts = [0_usize; 3];
    let mut conflicts = 0;
    for seed in 0_u8..96 {
        let mut book = Parties::default();
        let random = ContentHash::hash(&[15, seed]);
        let choices = random.as_bytes();
        let n = 3 + choices[0] % 6;
        let group: Vec<_> = (0..n)
            .map(|i| {
                book.control(decision(&format!("party-{seed}-{i}"), i + 1))
                    .unwrap()
            })
            .collect();
        assert_eq!(group.iter().collect::<BTreeSet<_>>().len(), usize::from(n));
        let mut marks = BTreeMap::<String, BTreeSet<PartyId>>::new();
        let mut relations = Vec::new();
        for (i, &holder) in group.iter().enumerate() {
            if i > 0 {
                let earlier = group[usize::from(choices[i]) % i];
                let kind = usize::from(choices[8 + i] % 3);
                let edge = match kind {
                    0 => (earlier, PartyRelation::ParentOf(holder)),
                    1 => (holder, PartyRelation::SubsidiaryOf(earlier)),
                    _ => (holder, PartyRelation::AffiliateOf(earlier)),
                };
                counts[kind] += 1;
                relations.push(edge);
                book.relate(
                    edge.0,
                    edge.1,
                    &decision("relation", choices[i]).observation,
                )
                .unwrap();
            }
            // One unambiguous name, one guaranteed collision on a related
            // pair, and a randomly shared set of historical names.
            let mut names = vec![format!("S{i}"), format!("M{}", choices[16 + i] % n)];
            if i < 2 {
                names.push("GROUP".into());
            }
            for name in names {
                alias(&mut book, &src, holder, &name, choices[24 + i]);
                marks.entry(name).or_default().insert(holder);
            }
        }
        for (name, ids) in marks {
            let expected = if ids.len() == 1 {
                Resolution::Known(*ids.first().unwrap())
            } else {
                conflicts += 1;
                Resolution::Conflicted
            };
            assert_eq!(
                book.resolve(&src, &mark(&name), cut).resolution,
                expected,
                "seed={seed} mark={name} holders={ids:?}"
            );
            assert_eq!(
                book.resolve(&other, &mark(&name), cut).resolution,
                Resolution::Unresolved
            );
        }
        for (holder, relationship) in relations {
            let p = book.get(holder).unwrap();
            assert_eq!(p.id, holder);
            assert!(p.relations.iter().any(|v| v.value == relationship));
        }
        for (i, holder) in group.iter().enumerate() {
            assert_eq!(book.decisions(*holder).len(), 1);
            assert_eq!(
                book.decisions(*holder)[0].entity.0,
                format!("party-{seed}-{i}")
            );
        }
    }
    assert!(counts.into_iter().all(|n| n > 0));
    assert!(conflicts >= 96);
    eprintln!(
        "96 graphs, parent/subsidiary/affiliate edges={counts:?}, ambiguous marks={conflicts}"
    );
}
