//! BD-0066. A small, reproducible NARN cut. All seven arcs, nine
//! endpoint nodes and sampled Form 71 observations are real records.
//! The camera window, authorizations and trial are fixtures, not a
//! publisher release or evidence for a public-network claim.
use super::*;
use frr_net::schema::{
    Graph,
    opening::{MesoOpening, OpeningFault as InputFault},
};
use frr_net::{opening::Fault, project::ProjectFault};

// Byte slices of the checked Iowa extract. Re-encoding the page through
// floating point would change the submitted decimal geometry tokens.
fn excerpt(input: &[u8], keep: &[u32]) -> Vec<u8> {
    let (_, page) = std::str::from_utf8(input)
        .unwrap()
        .split_once('\n')
        .unwrap();
    let (prefix, body) = page.split_once("\"features\":[").unwrap();
    let mut ids = Vec::new();
    let mut rows = Vec::new();
    for row in body
        .strip_suffix("]}\n")
        .unwrap()
        .split(",{\"attributes\":")
    {
        let body = row.strip_prefix("{\"attributes\":").unwrap_or(row);
        let id = body
            .strip_prefix("{\"OBJECTID\":")
            .unwrap()
            .split_once(',')
            .unwrap()
            .0
            .parse::<u32>()
            .unwrap();
        if keep.contains(&id) {
            ids.push(id);
            rows.push(format!("{{\"attributes\":{body}"));
        }
    }
    assert_eq!(ids, keep);
    let ids = ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",");
    format!("{{\"objectIdFieldName\":\"OBJECTID\",\"objectIds\":[{ids}]}}\n{prefix}\"features\":[{}]}}\n",rows.join(",")).into_bytes()
}

fn regional() -> (NarnSet, Inventory) {
    let lines = parse(
        NarnLinesParser,
        narn::lines_schema(),
        LINES,
        &excerpt(
            &lines_capture(),
            &[16704, 44247, 51227, 263555, 273619, 273746, 273871],
        ),
        1_792_540_079_731,
        1_796_017_834_944,
    );
    let nodes = parse(
        NarnNodesParser,
        narn::nodes_schema(),
        NODES,
        &excerpt(
            &nodes_capture(),
            &[
                89300, 89327, 110886, 110903, 111715, 111764, 111792, 114943, 115241,
            ],
        ),
        1_792_540_624_611,
        1_796_018_230_215,
    );
    assert_eq!(narn::integrity(&lines.1.rows, &nodes.1.rows).resolved, 7);
    let set = NarnSet::with_members(lines, nodes, false, &[READ_SCOPE]);

    // A deliberately finite observation sample. Missing observations
    // are a sampling stratum, never a zero in a statewide rate estimate.
    let data = crossings_capture();
    let mut csv = std::str::from_utf8(&data).unwrap().split_inclusive('\n');
    let mut rows = csv.next().unwrap().to_owned();
    let keep = [
        "381526A", "381527G", "381528N", "381529V", "840234W", "190600Y", "190601F", "190602M",
        "190603U", "190604B", "190605H", "190607W", "190608D", "190609K", "190610E", "190611L",
        "922480K",
    ];
    for row in csv {
        if row.split(',').nth(7).is_some_and(|key| keep.contains(&key)) {
            rows.push_str(row);
        }
    }
    assert_eq!(rows.lines().count(), keep.len() + 1);
    (set, Inventory::read(rows.as_bytes(), 1_796_017_863_564))
}

#[test]
fn roadbed_opening_replays_authorized_meso_record() {
    let (set, inventory) = regional();
    let access = Grant(Cell::new(true));
    let projector = interpreted(&set, &access);
    let mut req = record(ADMITTED_AT);
    req.region.0 = "US".into();
    let book = ledger(vec![]);
    let read = || projector.meso_opening(&book, &req, Some(inventory.pin()));
    let packet = read().unwrap();
    let pin = packet.commitment().unwrap();
    let bytes = packet.canonical_bytes().unwrap();
    let (request, receipt) = packet.resolve_inputs(pin).unwrap();
    assert_eq!(request, req);
    let linked = projector
        .linkage(&book, &req, Some(inventory.pin()))
        .unwrap();
    assert_eq!(receipt.digest(), linked.record().receipt.digest());
    assert_eq!(receipt.merkle_root, packet.graph_root());
    assert_eq!(
        Graph::from_bytes(&packet.graph).unwrap(),
        linked.record().graph
    );
    assert_eq!(packet, MesoOpening::from_bytes(&bytes).unwrap());
    assert_eq!(packet.support.len(), 6);
    assert!(packet.support.iter().any(|l| l.sections.len() == 2
        && l.sections[0].county_fips != l.sections[1].county_fips
        && l.crossing_mm.len() >= 3));
    println!(
        "BD-0066 receipt={} input={pin} file={} observations={:?}",
        receipt.digest(),
        ContentHash::hash(&bytes),
        packet
            .support
            .iter()
            .map(|s| s.crossing_mm.len())
            .collect::<Vec<_>>()
    );
    assert_eq!(
        bytes.as_slice(),
        include_bytes!("../../../../../../fixtures/net/linkage/roadbed.json"),
        "BD-0066 Test Track must open exactly the bytes exported by Roadbed"
    );
    let mut altered = packet.clone();
    altered.members.swap(0, 1);
    assert_eq!(altered.resolve_inputs(pin), Err(InputFault::Admission));
    let mut altered = packet.clone();
    altered.linkage.as_mut().unwrap().strata[0] ^= 1;
    assert_ne!(altered.graph_root(), receipt.merkle_root);
    let mut altered = packet.clone();
    altered.support[0].sections[0].length_mm += 1;
    assert_eq!(
        altered.resolve_inputs(pin),
        Err(InputFault::InputCommitment)
    );
    let mut missing = inventory.pin();
    missing.admission = set.admitted.members.values().next().unwrap().admission;
    assert!(matches!(
        projector.meso_opening(&book, &req, Some(missing)),
        Err(Fault::Linkage(_))
    ));
    let plain = projector.meso_opening(&book, &req, None).unwrap();
    assert!(plain.support.iter().all(|s| s.crossing_mm.is_empty()));
    let raw = projector.record(&book, &req).unwrap();
    assert_eq!(plain.graph_root(), raw.receipt.merkle_root);
    assert_ne!(plain.graph_root(), packet.graph_root());
    access.0.set(false);
    assert_eq!(
        projector.meso_opening(&book, &req, None),
        Err(Fault::Projection(ProjectFault::AccessDenied))
    );
    assert!(read().is_err());
    access.0.set(true);
    assert_eq!(read().unwrap().canonical_bytes().unwrap(), bytes);
}
