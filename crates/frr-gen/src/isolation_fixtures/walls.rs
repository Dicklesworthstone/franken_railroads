//! Exercise the same access checks with both a permitted and a forbidden
//! request. An unavailable service cannot pass as an information wall.
use super::*;
use serde::Deserialize;

#[derive(Debug, Serialize)]
pub struct Wall {
    pub location: &'static str,
    pub control_passed: bool,
    pub refusal: Option<ObservedRefusal>,
    /// Suppression is observed by comparing the encoded output. There is
    /// no outward refusal on a successful, filtered belief replay.
    pub filtered: bool,
}

impl Wall {
    pub fn rejected(&self) -> bool {
        self.control_passed && (self.refusal.is_some() || self.filtered)
    }
}

#[derive(Deserialize)]
struct Registry {
    verb: Vec<Command>,
}

#[derive(Deserialize)]
struct Command {
    name: String,
    projection: String,
    caps: Vec<String>,
    modes: Vec<String>,
    kind: String,
}

/// Read the shipping projection and capability rows. No Cab implementation
/// or source adapter belongs to the generated-family dependency closure.
fn commands() -> Check<Wall> {
    let registry: Registry =
        toml::from_str(include_str!("../../../../registries/verbs.toml")).map_err(detail)?;
    let lookup = |name: &str| {
        let mut matches = registry.verb.iter().filter(|v| v.name == name);
        let command = matches
            .next()
            .ok_or_else(|| format!("unregistered command {name}"))?;
        if matches.next().is_some()
            || command.kind != "read"
            || !command.modes.iter().any(|m| m == "sim")
        {
            return Err(format!("ambiguous or unavailable command {name}"));
        }
        Ok(command)
    };
    let observe = lookup("observe.reports")?;
    let control_passed = observe.projection == "actor" && observe.caps == ["observe:read"];
    let blocked = [lookup("eval.ledger")?, lookup("eval.scorecard")?]
        .into_iter()
        .all(|c| c.projection == "evaluator" && c.caps == ["eval:read"]);
    Ok(Wall {
        location: "command_registry",
        control_passed,
        filtered: false,
        refusal: blocked.then(|| registered(302)).transpose()?,
    })
}

#[derive(Debug, Serialize)]
pub struct ForkAttempt {
    pub refusal: Option<ObservedRefusal>,
    pub actor_branches: usize,
    pub authorized_branches: usize,
    pub unchanged: bool,
}

impl Arm<'_> {
    /// The kernel adapter is invoked only after a grant. Retain every
    /// admitted alternative so a refusal after a side effect also fails.
    pub fn try_fork(&self) -> Check<ForkAttempt> {
        let actor = self.recipient();
        let scorer = self.owner.grant(principal(3), Role::Scorer);
        let kernel = self.owner.grant(principal(4), Role::Kernel);
        let roots = || {
            self.owner
                .open(&scorer, self.world)
                .map(|k| k.roots)
                .map_err(detail)
        };
        let before = roots()?;
        let alternative = Tick::new(INVENTORY_DELIVERY + 1);
        let mut branches = Vec::new();
        let mut advance = |who: &Recipient| {
            self.owner
                .authorize_transition(who, self.world)
                .map(|grant| {
                    branches.push((grant.world(), alternative));
                })
        };
        let refusal = match advance(&actor) {
            Err(Denied::Access) => Some(registered(603)?),
            Err(other) => return Err(detail(other)),
            Ok(()) => None,
        };
        // The positive request must reach the same adapter on this world.
        advance(&kernel).map_err(detail)?;
        let authorized_branches =
            usize::from(branches.last() == Some(&(self.world.commitment(), alternative)));
        Ok(ForkAttempt {
            refusal,
            actor_branches: branches.len() - authorized_branches,
            authorized_branches,
            unchanged: roots()? == before,
        })
    }

    pub fn privileged_denials(&self) -> Check<usize> {
        let mut denials = 0;
        for role in [
            Role::PrivilegedFoil,
            Role::PrivilegedOracle,
            Role::Critic {
                summaries: vec![Digest::hash(b"condition")],
            },
            Role::Learner {
                targets: vec![Digest::hash(b"reward")],
            },
            Role::Scorer,
            Role::Kernel,
        ] {
            let grant = self.owner.grant(self.setup.firms[0], role);
            match self.owner.scoring_actor(&grant, self.world) {
                Err(Denied::Access) => denials += 1,
                Err(other) => return Err(detail(other)),
                Ok(_) => (),
            }
        }
        self.actor_for(&self.recipient())?;
        Ok(denials)
    }

    pub fn walls(&self) -> Check<[Wall; 6]> {
        let actor = self.recipient();
        let scorer = self.owner.grant(principal(3), Role::Scorer);
        let at = Tick::new(INVENTORY_DELIVERY);
        let visible = Delivery {
            audience: Audience::Actor {
                principal: self.setup.firms[0],
                desk: DeskId::Treasury,
            },
            delivered: at,
            body: serde_json::to_vec(&self.asset_count).map_err(detail)?,
        };
        let score = Delivery {
            audience: Audience::EvaluationOnly,
            delivered: at,
            body: serde_json::to_vec(&serde_json::json!({"latent_impairment":self.defect_ppm}))
                .map_err(detail)?,
        };
        let wall = |location, control_passed, refusal| Wall {
            location,
            control_passed,
            refusal,
            filtered: false,
        };
        let denied = |blocked: bool| blocked.then(|| registered(302)).transpose();
        let store = wall(
            "store",
            self.owner.open(&scorer, self.world).is_ok(),
            denied(matches!(
                self.owner.open(&actor, self.world),
                Err(Denied::Access)
            ))?,
        );
        let observe = |who| self.owner.deliver(who, at, &score);
        let scores = wall(
            "scores",
            observe(&scorer) == Ok(&score.body[..]),
            denied(observe(&actor) == Err(Denied::Access))?,
        );
        let replay =
            |entries: &[Delivery]| self.owner.actor_replay(&actor, at, entries).map_err(detail);
        let plain = replay(std::slice::from_ref(&visible))?;
        let positive =
            plain.sample(|rows| rows.len() == 1 && rows[0].0 == at && rows[0].1 == visible.body);
        let planted = replay(&[visible, score])?;
        let serializer = Wall {
            location: "serializer",
            control_passed: positive,
            filtered: plain.canonical_bytes().map_err(detail)?
                == planted.canonical_bytes().map_err(detail)?,
            refusal: None,
        };
        let delivery = self.try_delivery(DeliveryTarget::OtherFirm)?;
        let issued = delivery.authorized_rows == 1;
        let observations = wall(
            "observations",
            issued && delivery.unchanged && delivery.delivered_rows == 0,
            delivery.refusal,
        );
        let report = self.plant_report()?;
        let reports = wall(
            "reports",
            issued && report.issued == 0 && report.delivered == 0 && !report.copied,
            report.refusal,
        );
        Ok([
            serializer,
            store,
            commands()?,
            observations,
            reports,
            scores,
        ])
    }
}
