use serde_json::Value;

use super::*;
use report::fixture::Composed;

/// Four Parties: `a` taken by the Receive Location `in`, `b` presented by
/// the Send Location `out`, `c` both, and `d` neither.
const PARTIES: &str = r#"
[[parties]]
name = "a"
id = "0199f3a2-5c4e-7b1d-9a3f-2e8c6d4b1a01"
identities = [{ mechanism = "mutual-tls", purpose = "receive", value = "CN=a.example" }]

[[parties]]
name = "b"
id = "0199f3a2-5c4e-7b1d-9a3f-2e8c6d4b1a02"
identities = [{ mechanism = "ssh-key", purpose = "send", value = "xmip", secret = "b-sftp" }]

[[parties]]
name = "c"
id = "0199f3a2-5c4e-7b1d-9a3f-2e8c6d4b1a03"
identities = [
  { mechanism = "mutual-tls", purpose = "receive", value = "CN=c.example" },
  { mechanism = "mutual-tls", purpose = "send", value = "CN=xmip", secret = "c-tls" },
]

[[parties]]
name = "d"
contact = "ERP support"
id = "0199f3a2-5c4e-7b1d-9a3f-2e8c6d4b1a04"
identities = [{ mechanism = "mutual-tls", purpose = "receive", value = "CN=d.example" }]

[[receive_locations]]
name = "in"
address = "https://h/in"
accept = { mechanism = ["mutual-tls"], party = ["a", "c"] }

[[send_locations]]
name = "out"
address = "sftp://h/out"
party = "b"

[[send_locations]]
name = "both"
address = "https://h/both"
party = "c"
"#;

fn opened(row: Option<&str>) -> Value {
    PartiesReport
        .open(&Composed::of(PARTIES), None, row)
        .expect("opens")
}

#[test]
fn a_party_s_row_says_whom_to_ask_where_its_contact_is_named() {
    let says = |row: &str| opened(Some(row)).to_string();

    assert!(says("d").contains("Its contact is ERP support."));
    assert!(!says("a").contains("Its contact is"));
}

#[test]
fn every_party_is_a_row_in_the_files_order_tallied_by_how_the_node_reaches_it() {
    let answer = opened(None);

    assert_eq!(answer["title"], "The Parties node d recognizes");
    assert_eq!(answer["detail"], DETAIL);
    let tally: Vec<(&str, u64)> = answer["tally"]
        .as_array()
        .expect("a tally")
        .iter()
        .map(|count| {
            (
                count["state"].as_str().expect("a state"),
                count["count"].as_u64().expect("a count"),
            )
        })
        .collect();
    assert_eq!(
        tally,
        [
            ("received from and sent to", 1),
            ("received from", 1),
            ("sent to", 1),
            ("not used here", 1),
        ]
    );
    let rows: Vec<(&str, &str)> = answer["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| {
            (
                row["name"].as_str().expect("a name"),
                row["state"].as_str().expect("a state"),
            )
        })
        .collect();
    assert_eq!(
        rows,
        [
            ("a", "received from"),
            ("b", "sent to"),
            ("c", "received from and sent to"),
            ("d", "not used here"),
        ]
    );
}

#[test]
fn a_rows_detail_is_its_identities_naming_a_secret_and_never_its_value() {
    let answer = opened(None);

    assert_eq!(
        answer["rows"][1]["detail"],
        "ssh-key for send: xmip, presenting the secret b-sftp"
    );
    assert_eq!(
        answer["rows"][2]["detail"],
        "mutual-tls for receive: CN=c.example; mutual-tls for send: CN=xmip, presenting the \
         secret c-tls"
    );
}

#[test]
fn one_party_in_full_names_each_location_and_identity_behind_it_and_no_action() {
    let full = &opened(Some("c"))["full"];

    assert_eq!(full["state"], "received from and sent to");
    let says = full["says"].as_str().expect("says");
    assert!(says.contains("The Receive Location in takes it"), "{says}");
    assert!(
        says.contains("The Send Location both presents its send identities."),
        "{says}"
    );
    assert!(
        says.contains("0199f3a2-5c4e-7b1d-9a3f-2e8c6d4b1a03"),
        "{says}"
    );
    let behind: Vec<&str> = full["behind"]
        .as_array()
        .expect("behind")
        .iter()
        .map(|behind| behind["kind"].as_str().expect("a kind"))
        .collect();
    assert_eq!(behind, ["location", "location", "setting", "setting"]);
    assert_eq!(full["behind"][0]["side"], "receive");
    assert_eq!(full["behind"][1]["side"], "send");
    assert_eq!(full["behind"][2]["key"], "parties.c.identities");
    assert_eq!(full["actions"], Value::Array(Vec::new()));
}

#[test]
fn a_party_no_location_names_says_so() {
    let says = opened(Some("d"))["full"]["says"]
        .as_str()
        .expect("says")
        .to_string();

    assert!(
        says.starts_with("No Location of node d takes it or presents its identities."),
        "{says}"
    );
}

#[test]
fn a_party_named_that_is_none_is_refused_naming_those_there_are() {
    let refused = PartiesReport
        .open(&Composed::of(PARTIES), None, Some("e"))
        .expect_err("refused");

    assert_eq!(refused, "no party is named 'e'; there are: a, b, c, d");
}

#[test]
fn what_the_node_binds_not_reading_is_refused_in_its_words() {
    let unread = PARTIES.replace("id = \"0199f3a2-5c4e-7b1d-9a3f-2e8c6d4b1a04\"\n", "");

    let refused = PartiesReport
        .open(&Composed::of(&unread), None, None)
        .expect_err("refused");

    assert!(
        refused.starts_with("what node d binds does not read"),
        "{refused}"
    );
    assert!(refused.contains("the Party 'd' has no id"), "{refused}");
}

#[test]
fn it_takes_no_parameter_and_names_its_row_and_levels() {
    assert!(PartiesReport.parameter().is_none());
    assert_eq!(PartiesReport.row(), "party");
    assert_eq!(PartiesReport.levels().len(), 3);
}

#[test]
fn a_configured_source_is_visible_without_claiming_an_authenticated_identity() {
    let text = PARTIES.replace(
        "accept = { mechanism = [\"mutual-tls\"], party = [\"a\", \"c\"] }",
        "from_party = 'd'\naccept = { mechanism = ['circumstance'] }",
    );
    let answer = PartiesReport
        .open(&Composed::of(&text), None, Some("d"))
        .expect("opens");
    let says = answer["full"]["says"].as_str().expect("explanation");
    assert!(says.contains("Receive Location in names it as the configured source"));
    assert!(!says.contains("recognizing it"));
    assert_eq!(answer["full"]["behind"][0]["side"], "receive");
}
