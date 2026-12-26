//! Visibility checks are over what a recipient actually receives. Evaluator
//! commitments and sealed prefixes deliberately differ between the twins.
use super::*;

struct Observation {
    batch: RenderedBatch,
    bytes: Vec<u8>,
    early_refusal: bool,
    access_refusal: bool,
    before: Vec<u8>,
    after: Vec<u8>,
    delivered_ms: i64,
}

impl Observation {
    fn same_view(&self, other: &Self) -> bool {
        self.early_refusal == other.early_refusal
            && self.access_refusal == other.access_refusal
            && self.delivered_ms == other.delivered_ms
            && self.before == other.before
            && self.after == other.after
            && self.bytes == other.bytes
    }
}

impl Shortline {
    pub(super) fn actor_fetch(&self) -> Value {
        let to = self.owner.grant(person(1), actor());
        let opened = self.owner.open(&to, &self.sealed);
        let refused = matches!(opened, Err(Denied::Access));
        // Probe the same handle the actor holds. Never serialize a private
        // value, even when the planted accessor really returns one.
        #[cfg(feature = "plant-truth-accessor")]
        let leaked = self.sealed.private_shippers().is_some();
        #[cfg(not(feature = "plant-truth-accessor"))]
        let leaked = opened.is_ok();
        json!({"authorization_refused":refused,"truth_obtained":leaked,
            "plant_active":cfg!(feature="plant-truth-accessor")})
    }

    fn mileage_id(&self) -> Probe<OperatorVersionId> {
        self.series
            .iter()
            .find_map(|(s, r)| (*s == Series::TrainMiles).then_some(r.operator))
            .ok_or_else(|| "missing Form 55 operator".into())
    }

    fn observation(
        &self,
        owner: &Evaluator,
        sealed: &SealedWorld,
        change: bool,
    ) -> Probe<Observation> {
        let mut session = self.begin(owner, sealed)?;
        let p = checked(
            "commit",
            session.commit(session.prefix(), CUT, &self.frame(change)?),
        )?;
        let batch = checked(
            "Form 55",
            session.render(self.mileage_id()?, window(CUT), p),
        )?;
        checked("validate disclosure", batch.validate())?;
        let release = &batch.manifest().release;
        let to = owner.grant(person(1), actor());
        let access_refusal = matches!(owner.open(&to, sealed), Err(Denied::Access));
        let early = Tick::new(release.delivered_ms - 1);
        let at = Tick::new(release.delivered_ms);
        let early_refusal = matches!(
            session.deliver(&batch, &to, early, None),
            Err(RenderError::OutOfScope)
        );
        let bytes = checked("first delivery", session.deliver(&batch, &to, at, None))?;
        let rows = [Delivery {
            audience: release.recipient.clone(),
            delivered: at,
            body: bytes.clone(),
        }];
        let replay = |tick: Tick, expected: usize| -> Probe<Vec<u8>> {
            let view = checked("replay", owner.actor_replay(&to, tick, &rows))?;
            if view.sample(|r| r.len()) != expected {
                return Err("delivery visible at wrong tick".into());
            }
            checked("actor bytes", view.canonical_bytes())
        };
        Ok(Observation {
            bytes,
            early_refusal,
            access_refusal,
            before: replay(early, 0)?,
            after: replay(at, 1)?,
            delivered_ms: at.get(),
            batch,
        })
    }

    pub(super) fn system_report(&self) -> Probe<RenderedBatch> {
        let obs = self.observation(&self.owner, &self.sealed, false)?;
        if obs.bytes != obs.batch.payload() || obs.batch.origin() != self.origin() {
            return Err("delivered report identity or bytes differ".into());
        }
        Ok(obs.batch)
    }

    pub(super) fn twins(&self) -> Probe<Value> {
        let mut family = Mini::new(hazard(None));
        family.private_shippers = d(96);
        let (other, twin) = draw_family(&self.mirror, family);
        let left = checked(
            "open left twin",
            self.owner
                .open(&self.owner.grant(person(2), Role::Scorer), &self.sealed),
        )?;
        let right = checked(
            "open right twin",
            other.open(&other.grant(person(2), Role::Scorer), &twin),
        )?;
        let hidden_changed = left.shippers.private != right.shippers.private
            && left.roots.truth != right.roots.truth
            && left.roots.observations == right.roots.observations
            && self.sealed.commitment() != twin.commitment();
        let a = self.observation(&self.owner, &self.sealed, false)?;
        let b = self.observation(&other, &twin, false)?;
        let visible = self.observation(&other, &twin, true)?;
        Ok(
            json!({"private_changed":hidden_changed,"same_view":a.same_view(&b),
            "refused_before":a.early_refusal && a.access_refusal,
            "delivery_ms":a.delivered_ms,"bytes":a.bytes.len(),
            "visible_control":a.before==visible.before && a.after!=visible.after
                && a.bytes!=visible.bytes && !a.same_view(&visible)}),
        )
    }

    pub(super) fn future(&self) -> Probe<Value> {
        let mut session = self.begin(&self.owner, &self.sealed)?;
        let mut events = self.frame(false)?;
        let id = self.mileage_id()?;
        let input = &self.mirror.card(id).ok_or("missing Form 55")?.input_schema;
        let position = events
            .iter()
            .position(|e| &e.schema == input)
            .ok_or("missing month")?;
        let old = events[position].observed_ms;
        events[position].observed_ms = CUT + 1;
        let original = session.prefix();
        let rejected = matches!(
            session.commit(original, CUT, &events),
            Err(RenderError::OutOfScope)
        );
        let result = session.render(id, window(CUT), session.prefix());
        let unchanged = session.prefix() == original && session.next_release() == Some(CUT);
        // Restore only the observation clock. A permanently unusable mirror
        // would also refuse the future observation, so require recovery.
        events[position].observed_ms = old;
        let recovered = session
            .commit(original, CUT, &events)
            .and_then(|prefix| session.render(id, window(CUT), prefix))
            .and_then(|b| b.validate())
            .is_ok();
        Ok(
            json!({"future_commit_refused":rejected,"no_batch":result.is_err(),
            "out_of_scope":matches!(result,Err(RenderError::OutOfScope)),
            "unchanged":unchanged,"recovered":recovered}),
        )
    }
}
