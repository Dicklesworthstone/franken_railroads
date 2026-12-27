use super::*;

fn frames(framer: &mut Framer, bytes: &[u8]) -> Vec<Frame> {
    let mut out = Vec::new();
    framer.push(bytes, &mut out);
    out
}

#[test]
fn framer_splits_lines_and_holds_a_partial_one() {
    let mut f = Framer::new(64);
    let got = frames(&mut f, b"{\"a\":1}\n{\"b\":2}\n{\"c\"");
    assert_eq!(
        got,
        vec![
            Frame::Line(b"{\"a\":1}".to_vec()),
            Frame::Line(b"{\"b\":2}".to_vec())
        ]
    );
    assert_eq!(f.pending(), 4, "the partial line waits for its newline");
    assert_eq!(
        frames(&mut f, b":3}\n"),
        vec![Frame::Line(b"{\"c\":3}".to_vec())]
    );
    assert_eq!(f.pending(), 0);
}

#[test]
fn framer_bounds_an_oversize_line_and_resumes_after_it() {
    let mut f = Framer::new(8);
    // Over the cap within one push, then within a split push.
    assert_eq!(
        frames(&mut f, b"123456789\nok\n"),
        vec![Frame::Oversize, Frame::Line(b"ok".to_vec())]
    );
    assert!(frames(&mut f, b"12345").is_empty());
    assert_eq!(frames(&mut f, b"6789"), vec![Frame::Oversize]);
    assert_eq!(f.pending(), 0, "an oversize line is never buffered");
    assert!(
        frames(&mut f, b"xxxxxxxxxxxxxxxx").is_empty(),
        "still discarding"
    );
    assert_eq!(
        frames(&mut f, b"\nnext\n"),
        vec![Frame::Line(b"next".to_vec())]
    );
    // Exactly the cap is accepted.
    assert_eq!(
        frames(&mut f, b"12345678\n"),
        vec![Frame::Line(b"12345678".to_vec())]
    );
}

#[test]
fn profile_admits_only_its_identities() {
    let dev = Profile::development(501);
    assert_eq!(dev.kind(), ProfileKind::Development);
    assert!(dev.admits(501));
    assert!(!dev.admits(0), "root is not the development owner");
    let deployed = Profile::deployed([7, 9]);
    assert_eq!(deployed.kind(), ProfileKind::Deployed);
    assert!(deployed.admits(9) && !deployed.admits(8));
    assert!(!Profile::deployed([]).admits(501));
}

#[test]
fn own_uid_is_the_kernel_view_of_this_process() {
    let uid = own_uid().expect("socket pair credentials");
    let dir = std::env::temp_dir();
    let probe = dir.join(format!("frrd-uid-{}", std::process::id()));
    fs::create_dir_all(&probe).expect("probe directory");
    let owner = fs::metadata(probe).expect("probe metadata").uid();
    assert_eq!(
        uid, owner,
        "a directory this process creates is owned by its uid"
    );
}

#[test]
fn requests_parse_against_the_registry() {
    let r = registry();
    let ok = parse_request(r, br#"{"v":1,"req":"q:1","verb":"world.list","input":{}}"#)
        .unwrap_or_else(|u| panic!("valid request refused: {u:?}"));
    assert_eq!(ok.req, "q:1");
    assert_eq!(ok.entry.verb.name.0, "world.list");
    let no_input = parse_request(r, br#"{"v":1,"req":"q:2","verb":"world.list"}"#);
    assert!(no_input.is_ok(), "an absent input is the empty object");
}

#[test]
fn every_malformed_line_is_a_usage_error() {
    let r = registry();
    let cases: [(&[u8], Option<&str>, &str); 9] = [
        (b"not json", None, "malformed"),
        (b"[1,2]", None, "malformed"),
        (br#"{"v":1,"verb":"world.list"}"#, None, "malformed"),
        (
            br#"{"v":1,"req":"","verb":"world.list"}"#,
            None,
            "malformed",
        ),
        (
            br#"{"v":2,"req":"q:1","verb":"world.list"}"#,
            Some("q:1"),
            "malformed",
        ),
        (
            br#"{"v":1,"req":"q:1","verb":"world.list","extra":0}"#,
            Some("q:1"),
            "malformed",
        ),
        (br#"{"v":1,"req":"q:1"}"#, Some("q:1"), "malformed"),
        (
            br#"{"v":1,"req":"q:1","verb":"world.teleport"}"#,
            Some("q:1"),
            "unknown_verb",
        ),
        (
            br#"{"v":1,"req":"q:1","verb":"world.list","input":{"nope":1}}"#,
            Some("q:1"),
            "bad_input",
        ),
    ];
    for (line, req, error) in cases {
        let Err(u) = parse_request(r, line) else {
            panic!("{} parsed", String::from_utf8_lossy(line));
        };
        assert_eq!(
            (u.req.as_deref(), u.error),
            (req, error),
            "{}",
            String::from_utf8_lossy(line)
        );
        let reply = usage_reply(&u);
        assert_eq!(reply["exit"], 2);
        assert!(
            reply.get("refusal").is_none(),
            "a usage error has no refusal code"
        );
        assert_eq!(reply["event"], "frr.usage/1");
        assert_eq!(reply["req"], req.unwrap_or(""));
    }
    let long = format!(
        r#"{{"v":1,"req":"{}","verb":"world.list"}}"#,
        "q".repeat(MAX_REQ_BYTES + 1)
    );
    assert_eq!(
        parse_request(r, long.as_bytes()).err().map(|u| u.req),
        Some(None)
    );
}

#[test]
fn replies_keep_the_hard_false_flags() {
    let u = Usage::new(Some("q:9".into()), "malformed", "x");
    let reply = usage_reply(&u);
    for flag in frr_verbs::envelope::HARD_FALSE_FLAGS {
        assert_eq!(reply["flags"][flag], json!(false), "{flag}");
    }
    assert_eq!(reply["effect"]["execution_authorized"], json!(false));
}

#[test]
fn runtime_dir_is_created_0700_and_checked() {
    let base = std::env::temp_dir().join(format!("frrd-dir-{}", std::process::id()));
    let owner = own_uid().expect("uid");
    let fresh = base.join("fresh");
    prepare_runtime_dir(&fresh, owner).expect("fresh runtime directory");
    assert_eq!(fs::metadata(&fresh).expect("meta").mode() & 0o777, DIR_MODE);
    prepare_runtime_dir(&fresh, owner).expect("an existing 0700 directory is reused");

    let wide = base.join("wide");
    fs::create_dir_all(&wide).expect("wide dir");
    fs::set_permissions(&wide, fs::Permissions::from_mode(0o755)).expect("chmod");
    assert!(matches!(
        prepare_runtime_dir(&wide, owner),
        Err(SetupError::DirMode { mode: 0o755, .. })
    ));
    assert!(matches!(
        prepare_runtime_dir(&fresh, owner.wrapping_add(1)),
        Err(SetupError::DirOwner { .. })
    ));
    let file = base.join("file");
    fs::write(&file, b"").expect("file");
    assert!(matches!(
        prepare_runtime_dir(&file, owner),
        Err(SetupError::NotADirectory { .. })
    ));
}

#[test]
fn protocol_lines_parse_apart_from_verbs() {
    let r = registry();
    let hello = br#"{"v":1,"req":"h:1","event":"frr.session.hello/1","body":{"versions":[1]}}"#;
    let Ok(Line::Protocol(message)) = parse_line(r, hello) else {
        panic!("a hello is a protocol line");
    };
    assert_eq!(message.req, "h:1");
    assert_eq!(message.event, "frr.session.hello/1");
    assert_eq!(message.body, json!({"versions": [1]}));
    let cases: [(&[u8], &str); 4] = [
        (
            br#"{"v":1,"req":"h:1","event":"frr.session.bye/1"}"#,
            "unknown_event",
        ),
        (
            br#"{"v":1,"req":"h:1","event":"frr.session.hello/1","body":[1]}"#,
            "malformed",
        ),
        (
            br#"{"v":1,"req":"h:1","event":"frr.session.hello/1","verb":"world.list"}"#,
            "malformed",
        ),
        (hello, "malformed"),
    ];
    for (line, error) in cases {
        let Err(u) = parse_request(r, line) else {
            panic!("{} parsed as a verb request", String::from_utf8_lossy(line));
        };
        assert_eq!(u.error, error, "{}", String::from_utf8_lossy(line));
    }
}

#[test]
fn verb_requests_carry_their_token() {
    let r = registry();
    let line = br#"{"v":1,"req":"q:1","verb":"world.list","token":"frrt1.ab"}"#;
    let request = parse_request(r, line).unwrap_or_else(|u| panic!("refused: {u:?}"));
    assert_eq!(request.token.as_deref(), Some("frrt1.ab"));
    for bad in [
        &br#"{"v":1,"req":"q:1","verb":"world.list","token":""}"#[..],
        &br#"{"v":1,"req":"q:1","verb":"world.list","token":5}"#[..],
    ] {
        let Err(u) = parse_request(r, bad) else {
            panic!("{} parsed", String::from_utf8_lossy(bad));
        };
        assert_eq!(u.error, "malformed");
    }
}
