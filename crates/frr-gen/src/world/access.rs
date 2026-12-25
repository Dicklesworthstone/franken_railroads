//! Report delivery is separate from custody. A recipient never gets a
//! reference to the issuer, the undelivered rows or the secret store.
use super::*;
use frr_core::ids::{DeskId, PrincipalRef};
use std::sync::Arc;

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub enum Audience {
    Public {
        mirror: Digest,
        published: Tick,
    },
    Actor {
        principal: PrincipalRef,
        desk: DeskId,
    },
    Bilateral {
        parties: [PrincipalRef; 2],
        restriction: Digest,
    },
    Regulator {
        principal: PrincipalRef,
        filing: Digest,
        capability: Digest,
    },
    CriticOnly {
        summary: Digest,
    },
    TrainerOnly {
        target: Digest,
    },
    EvaluationOnly,
}

/// Roles are assigned by the trusted owner. A grant is good only with its
/// issuer. Oracle/foil runs can see designated evaluation reports, never
/// the answer key. An isolated learner has no concurrent actor grant.
#[derive(Clone, Debug)]
pub enum Role {
    Reader,
    Actor {
        desk: DeskId,
        uses: Vec<Digest>,
    },
    Regulator {
        filings: Vec<Digest>,
        capability: Digest,
    },
    Critic {
        summaries: Vec<Digest>,
    },
    Learner {
        targets: Vec<Digest>,
    },
    Scorer,
    PrivilegedOracle,
    PrivilegedFoil,
    Kernel,
}

pub struct Recipient {
    issuer: Arc<()>,
    principal: PrincipalRef,
    role: Role,
}

impl Recipient {
    pub(super) fn issued_by(&self, owner: &Evaluator) -> bool {
        Arc::ptr_eq(&self.issuer, &owner.issuer)
    }

    pub(crate) fn principal_id(&self) -> frr_core::ids::PrincipalId {
        self.principal.id
    }

    pub(crate) fn accepts(&self, access: frr_core::ids::AccessClass) -> bool {
        use frr_core::ids::AccessClass;
        match (&self.role, access) {
            (Role::Actor { .. }, AccessClass::Actor(id)) => self.principal.id == id,
            (Role::Critic { .. }, AccessClass::CriticOnly)
            | (Role::Learner { .. }, AccessClass::TrainerOnly)
            | (
                Role::Scorer | Role::PrivilegedOracle | Role::PrivilegedFoil,
                AccessClass::EvaluationOnly,
            ) => true,
            _ => false,
        }
    }

    pub(super) fn scorer(&self) -> bool {
        matches!(self.role, Role::Scorer)
    }

    fn admitted(&self, row: &Delivery, at: Tick) -> bool {
        if at < row.delivered {
            return false;
        }
        match (&row.audience, &self.role) {
            (Audience::Public { published, .. }, _) => *published <= at,
            (Audience::Actor { principal, desk }, Role::Actor { desk: assigned, .. }) => {
                *principal == self.principal && desk == assigned
            }
            (
                Audience::Bilateral {
                    parties,
                    restriction,
                },
                Role::Actor { uses, .. },
            ) => {
                parties[0] != parties[1]
                    && parties.contains(&self.principal)
                    && uses.contains(restriction)
            }
            (
                Audience::Regulator {
                    principal,
                    filing,
                    capability,
                },
                Role::Regulator {
                    filings,
                    capability: held,
                },
            ) => *principal == self.principal && capability == held && filings.contains(filing),
            (Audience::CriticOnly { summary }, Role::Critic { summaries }) => {
                summaries.contains(summary)
            }
            (Audience::TrainerOnly { target }, Role::Learner { targets }) => {
                targets.contains(target)
            }
            (
                Audience::EvaluationOnly,
                Role::Scorer | Role::PrivilegedOracle | Role::PrivilegedFoil,
            ) => true,
            _ => false,
        }
    }
}

/// Contents are already projected by the report producer. This layer never
/// infers public visibility from a release date on a private channel.
pub struct Delivery {
    pub audience: Audience,
    pub delivered: Tick,
    pub body: Vec<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Denied {
    Access,
    WrongWorld,
}

/// The actor can retain the delivered transcript for local sampling. It
/// has no evaluator reference, hidden channel count or truth cursor.
pub struct BeliefFork {
    transcript: Vec<(Tick, Vec<u8>)>,
}

impl BeliefFork {
    pub fn sample<T>(&self, model: impl FnOnce(&[(Tick, Vec<u8>)]) -> T) -> T {
        model(&self.transcript)
    }

    pub fn canonical_bytes(&self) -> Result<Vec<u8>, WorldError> {
        serde_json::to_vec(&("frr.actor.delivered/v1", &self.transcript))
            .map_err(|_| invalid("actor transcript"))
    }
}

/// Proof that the owner admitted this single world to the trusted kernel.
/// The kernel, not the evaluator or a belief fork, owns transition state.
pub struct KernelGrant(WorldCommitment);
impl KernelGrant {
    pub fn world(&self) -> WorldCommitment {
        self.0
    }
}

impl Evaluator {
    pub fn grant(&self, principal: PrincipalRef, role: Role) -> Recipient {
        Recipient {
            issuer: self.issuer.clone(),
            principal,
            role,
        }
    }

    pub fn deliver<'a>(
        &self,
        to: &Recipient,
        at: Tick,
        row: &'a Delivery,
    ) -> Result<&'a [u8], Denied> {
        if !to.issued_by(self) || !to.admitted(row, at) {
            return Err(Denied::Access);
        }
        Ok(&row.body)
    }

    pub fn actor_replay(
        &self,
        to: &Recipient,
        at: Tick,
        rows: &[Delivery],
    ) -> Result<BeliefFork, Denied> {
        if !to.issued_by(self) || !matches!(to.role, Role::Actor { .. }) {
            return Err(Denied::Access);
        }
        let mut transcript = rows
            .iter()
            .filter(|row| to.admitted(row, at))
            .map(|row| (row.delivered, row.body.clone()))
            .collect::<Vec<_>>();
        // Stable sort preserves the supplied ledger order at an equal tick.
        transcript.sort_by_key(|entry| entry.0);
        Ok(BeliefFork { transcript })
    }

    pub fn authorize_transition(
        &self,
        to: &Recipient,
        world: &SealedWorld,
    ) -> Result<KernelGrant, Denied> {
        if !to.issued_by(self) || !matches!(to.role, Role::Kernel) {
            return Err(Denied::Access);
        }
        self.record(world)?;
        Ok(KernelGrant(world.commitment()))
    }
}
