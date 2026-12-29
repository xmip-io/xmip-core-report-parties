//! The Parties Report (ADR-0072, amendments 2026-11-12 and 2026-12-09):
//! the Parties a node recognizes, each with the identities it is recognized
//! by and presented with, and the Locations of the node that take it or
//! present it.
//!
//! Data that already exists, read by section 25 itself
//! ([`report::catalog::Data::Read`]): the node's configuration as it is
//! handed in — `[[parties]]`, which every node's slice holds, and its
//! Locations, its own and those the Applications it binds put on it
//! (ADR-0019; ADR-0064). A Receive Location takes the Parties its
//! `accept.party` names; a Send Location presents the `send` identities of
//! the Party it, its Send Port or its Send Port Group names, as
//! [`configure::presenting::presents`] reads it, the one reading the
//! runtime starts by. It reads and changes nothing, and never a secret: an
//! identity names the secret it presents, never its value.

use std::borrow::Cow;
use std::error::Error;
use std::fmt::{self, Display, Formatter};

use configure::presenting::{Holder, presents};
use configure::{
    Bound, ConfiguredLocation, PartyConfiguration, PartyIdentity, XmipConfigurationDocument,
};
use serde_json::Value;
use xcore::settings::Applies;

use report::catalog::Probe;
use report::finding::Behind;
use report::quest::{Installation, bound};
use report::sheet::{Line, Sheet};

/// The Report's name, as it is listed and opened by.
pub const NAME: &str = "Parties";

/// What it covers, in a sentence.
pub const COVERS: &str = "The Parties each node recognizes, with the identities each is \
     recognized by and presented with.";

/// What one row is called.
pub const ROW: &str = "party";

/// What a row's detail is called: its identities.
pub const DETAIL: &str = "identities";

/// Its levels, the first first.
const LEVELS: [&str; 3] = [
    "the node, with a tally of its Parties by how the node reaches each",
    "a row per Party: how the node reaches it, and its identities",
    "one Party: its identifier, each identity it is recognized by or presented with, and \
     each Location that takes it or presents it",
];

/// How a node reaches a Party: the state of its row, in this order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reached {
    /// A Receive Location takes it and a Send Location presents it.
    Both,
    /// A Receive Location takes it.
    ReceivedFrom,
    /// A Send Location presents its `send` identities.
    SentTo,
    /// No Location of the node names it.
    NotHere,
}

impl Reached {
    /// Every state, in the order the tally shows them.
    const ALL: [Self; 4] = [Self::Both, Self::ReceivedFrom, Self::SentTo, Self::NotHere];

    /// Its words, as a row and the tally show it.
    const fn words(self) -> &'static str {
        match self {
            Self::Both => "received from and sent to",
            Self::ReceivedFrom => "received from",
            Self::SentTo => "sent to",
            Self::NotHere => "not used here",
        }
    }

    const fn of(received: bool, sent: bool) -> Self {
        match (received, sent) {
            (true, true) => Self::Both,
            (true, false) => Self::ReceivedFrom,
            (false, true) => Self::SentTo,
            (false, false) => Self::NotHere,
        }
    }
}

/// The words of every state, in order.
const STATES: [&str; 4] = [
    Reached::ALL[0].words(),
    Reached::ALL[1].words(),
    Reached::ALL[2].words(),
    Reached::ALL[3].words(),
];

/// The Parties Report, as section 25 reads it.
#[derive(Clone, Copy, Debug, Default)]
pub struct PartiesReport;

impl Probe for PartiesReport {
    fn parameter(&self) -> Option<(&str, Vec<&str>)> {
        None
    }

    fn row(&self) -> &str {
        ROW
    }

    fn levels(&self) -> &[&str] {
        &LEVELS
    }

    fn open(
        &self,
        installation: &dyn Installation,
        _: Option<&str>,
        row: Option<&str>,
    ) -> Result<Value, String> {
        let document = installation.configuration();
        let bound = bound(document)?;
        sheet(document, &bound)
            .map_err(|unsaid| unsaid.to_string())?
            .answered(row)
    }
}

/// Why the Parties a node recognizes cannot be said: whom a Send Location
/// presents does not read, in the words a node starting by it is refused
/// in.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Unsaid(String);

impl Display for Unsaid {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl Error for Unsaid {}

/// What the node `document` configures says of its Parties, with the
/// Locations `bound` puts on it: each row borrows its Party's name and its
/// Locations' names.
///
/// # Errors
/// Where whom a Send Location presents does not read, in the words a node
/// starting by it is refused in.
fn sheet<'d>(
    document: &'d XmipConfigurationDocument,
    bound: &'d Bound,
) -> Result<Sheet<'d>, Unsaid> {
    let receives: Vec<&ConfiguredLocation> = document
        .receive_locations
        .iter()
        .chain(&bound.receive_locations)
        .collect();
    let mut sends = Vec::with_capacity(document.send_locations.len() + bound.send_locations.len());
    for location in document.send_locations.iter().chain(&bound.send_locations) {
        let presented = presents(
            location,
            &bound.designed_send_ports,
            &bound.send_port_groups,
        )
        .map_err(Unsaid)?;
        if let Holder::Party(party) = presented.holder {
            let named = (presented.at != location.name).then(|| {
                format!(
                    ", as its {} '{}' names",
                    presented.level.title(),
                    presented.at
                )
            });
            sends.push(Sending {
                location: location.name.as_str(),
                party,
                named: named.unwrap_or_default(),
            });
        }
    }
    let node = &document.service.node_name;
    let lines = document
        .parties
        .iter()
        .map(|party| line(node, party, &receives, &sends))
        .collect();
    Ok(Sheet {
        title: format!("The Parties node {node} recognizes").into(),
        row: ROW,
        detail: DETAIL,
        states: &STATES,
        lines,
    })
}

/// A Send Location presenting a Party's `send` identities: the Location,
/// the Party, and where the Party is named when not on the Location
/// itself, completing a sentence.
struct Sending<'d> {
    location: &'d str,
    party: String,
    named: String,
}

/// One Party's row: how the node reaches it, from the Receive Locations
/// `receives` and the Send Locations `sends` with the Party each presents.
/// It borrows the Party's name and its Locations' names.
fn line<'d>(
    node: &str,
    party: &'d PartyConfiguration,
    receives: &[&'d ConfiguredLocation],
    sends: &[Sending<'d>],
) -> Line<'d> {
    let taking: Vec<&'d str> = receives
        .iter()
        .filter(|location| location.accept.party.contains(&party.name))
        .map(|location| location.name.as_str())
        .collect();
    let declared: Vec<&str> = receives
        .iter()
        .filter(|location| location.from_party.as_ref() == Some(&party.name))
        .map(|location| location.name.as_str())
        .collect();
    let presenting: Vec<&Sending<'d>> = sends
        .iter()
        .filter(|sending| sending.party == party.name)
        .collect();
    let reached = Reached::of(
        !taking.is_empty() || !declared.is_empty(),
        !presenting.is_empty(),
    );
    let mut said: Vec<Cow<'_, str>> = Vec::with_capacity(presenting.len() + 4);
    for name in &declared {
        said.push(Cow::Owned(format!(
            "Receive Location {name} names it as the configured source. \
             This label does not authenticate the caller."
        )));
    }
    if !taking.is_empty() {
        said.push(Cow::Owned(format!(
            "The Receive Location{} {} take{} it, recognizing it by its receive identities.",
            plural(taking.len()),
            taking.join(", "),
            if taking.len() == 1 { "s" } else { "" }
        )));
    }
    for sending in &presenting {
        said.push(Cow::Owned(format!(
            "The Send Location {} presents its send identities{}.",
            sending.location, sending.named
        )));
    }
    if reached == Reached::NotHere {
        said.push(Cow::Owned(format!(
            "No Location of node {node} takes it or presents its identities."
        )));
    }
    said.push(match &party.id {
        Some(id) => Cow::Owned(format!("Its identifier is {id}.")),
        None => Cow::Borrowed("It has no identifier."),
    });
    if let Some(contact) = &party.contact {
        said.push(Cow::Owned(format!("Its contact is {contact}.")));
    }
    let each: Vec<String> = party.identities.iter().map(said_of).collect();
    let detail = if each.is_empty() {
        Cow::Borrowed("none")
    } else {
        Cow::Owned(each.join("; "))
    };
    let mut behind: Vec<Behind<'d>> =
        Vec::with_capacity(taking.len() + presenting.len() + each.len());
    behind.extend(
        taking
            .iter()
            .chain(declared.iter().filter(|name| !taking.contains(name)))
            .map(|&name| Behind::location(Applies::Receive, name)),
    );
    behind.extend(
        presenting
            .iter()
            .map(|sending| Behind::location(Applies::Send, sending.location)),
    );
    let key = format!("parties.{}.identities", party.name);
    behind.extend(
        each.into_iter()
            .map(|identity| Behind::setting(key.clone(), identity)),
    );
    Line {
        name: party.name.as_str().into(),
        detail,
        state: reached.words(),
        says: said.join(" ").into(),
        behind,
        actions: Vec::new(),
    }
}

/// One identity in words: `mutual-tls for receive: CN=a.example`, and
/// `, presenting the secret a-sftp` where it names one, written onto the
/// words before it.
fn said_of(identity: &PartyIdentity) -> String {
    let mut said = format!(
        "{} for {}: {}",
        identity.mechanism,
        identity.purpose.word(),
        identity.value
    );
    if let Some(secret) = &identity.secret {
        said.push_str(", presenting the secret ");
        said.push_str(secret);
    }
    said
}

const fn plural(count: usize) -> &'static str {
    if count == 1 { "" } else { "s" }
}

#[cfg(test)]
mod tests;
