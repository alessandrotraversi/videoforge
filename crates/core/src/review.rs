//! Regole della revisione e della pubblicazione (ADR 0007).
//!
//! Gli stati possibili sono `proposed`, `approved`, `rejected` e
//! `published`. Una clip si approva o si scarta (anche cambiando idea prima
//! della pubblicazione), e si pubblica solo se è approvata. La regola sta qui,
//! nel motore, così vale per la CLI, per l'app e per qualsiasi script.

use crate::model::{ClipStatus, Clips, REVIEW_SCHEMA, Review, ReviewItem, Target};
use crate::{Error, Result};

impl Review {
    /// Una revisione nuova con tutte le clip in stato `proposed`.
    pub fn from_clips(clips: &Clips) -> Self {
        Self {
            schema_version: REVIEW_SCHEMA,
            items: clips
                .clips
                .iter()
                .map(|c| ReviewItem {
                    clip_id: c.id.clone(),
                    status: ClipStatus::Proposed,
                    title: None,
                    description: None,
                    decided_at: None,
                    targets: Vec::new(),
                })
                .collect(),
        }
    }

    pub fn item(&self, clip_id: &str) -> Result<&ReviewItem> {
        self.items
            .iter()
            .find(|i| i.clip_id == clip_id)
            .ok_or_else(|| Error::ClipNotFound(clip_id.to_owned()))
    }

    fn item_mut(&mut self, clip_id: &str) -> Result<&mut ReviewItem> {
        self.items
            .iter_mut()
            .find(|i| i.clip_id == clip_id)
            .ok_or_else(|| Error::ClipNotFound(clip_id.to_owned()))
    }

    /// Approva una clip per le piattaforme indicate. `now` è l'ora della decisione.
    pub fn approve(&mut self, clip_id: &str, targets: &[Target], now: &str) -> Result<()> {
        self.decide(clip_id, ClipStatus::Approved, now)?;
        let item = self.item_mut(clip_id)?;
        item.targets = targets.to_vec();
        Ok(())
    }

    /// Scarta una clip.
    pub fn reject(&mut self, clip_id: &str, now: &str) -> Result<()> {
        self.decide(clip_id, ClipStatus::Rejected, now)?;
        self.item_mut(clip_id)?.targets.clear();
        Ok(())
    }

    /// Cambia il titolo di una clip non ancora pubblicata.
    pub fn set_title(&mut self, clip_id: &str, title: impl Into<String>) -> Result<()> {
        let item = self.editable(clip_id)?;
        item.title = Some(title.into());
        Ok(())
    }

    /// Cambia la descrizione di una clip non ancora pubblicata.
    pub fn set_description(&mut self, clip_id: &str, description: impl Into<String>) -> Result<()> {
        let item = self.editable(clip_id)?;
        item.description = Some(description.into());
        Ok(())
    }

    /// Restituisce la clip solo se si può pubblicare, cioè se è approvata.
    pub fn ensure_publishable(&self, clip_id: &str) -> Result<&ReviewItem> {
        let item = self.item(clip_id)?;
        if item.status == ClipStatus::Approved {
            Ok(item)
        } else {
            Err(Error::NotApproved(clip_id.to_owned()))
        }
    }

    /// Segna una clip come pubblicata. Fallisce se non era approvata.
    pub fn mark_published(&mut self, clip_id: &str) -> Result<()> {
        self.ensure_publishable(clip_id)?;
        self.item_mut(clip_id)?.status = ClipStatus::Published;
        Ok(())
    }

    /// Clip approvate, nell'ordine di `review.json`.
    pub fn approved(&self) -> impl Iterator<Item = &ReviewItem> {
        self.items
            .iter()
            .filter(|i| i.status == ClipStatus::Approved)
    }

    /// Numero di clip per stato.
    pub fn count(&self, status: ClipStatus) -> usize {
        self.items.iter().filter(|i| i.status == status).count()
    }

    fn editable(&mut self, clip_id: &str) -> Result<&mut ReviewItem> {
        let item = self.item_mut(clip_id)?;
        if item.status == ClipStatus::Published {
            return Err(Error::InvalidTransition {
                clip_id: clip_id.to_owned(),
                from: ClipStatus::Published.as_str(),
                to: "modificata",
            });
        }
        Ok(item)
    }

    fn decide(&mut self, clip_id: &str, to: ClipStatus, now: &str) -> Result<()> {
        let item = self.item_mut(clip_id)?;
        let allowed = matches!(
            (item.status, to),
            (
                ClipStatus::Proposed | ClipStatus::Approved | ClipStatus::Rejected,
                ClipStatus::Approved | ClipStatus::Rejected
            )
        );
        if !allowed {
            return Err(Error::InvalidTransition {
                clip_id: clip_id.to_owned(),
                from: item.status.as_str(),
                to: to.as_str(),
            });
        }
        item.status = to;
        item.decided_at = Some(now.to_owned());
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{CLIPS_SCHEMA, Clip};

    const ORA: &str = "2026-12-12T15:02:00Z";

    fn revisione() -> Review {
        let clip = |id: &str| Clip {
            id: id.into(),
            start: 0.0,
            end: 30.0,
            reason: String::new(),
            title: "t".into(),
            description: "d".into(),
            hashtags: vec![],
        };
        Review::from_clips(&Clips {
            schema_version: CLIPS_SCHEMA,
            clips: vec![clip("c1"), clip("c2")],
        })
    }

    #[test]
    fn nuova_revisione_tutto_proposto() {
        let r = revisione();
        assert_eq!(r.count(ClipStatus::Proposed), 2);
        assert!(r.items.iter().all(|i| i.decided_at.is_none()));
    }

    #[test]
    fn senza_approvazione_non_si_pubblica() {
        let mut r = revisione();
        assert!(matches!(
            r.ensure_publishable("c1"),
            Err(Error::NotApproved(_))
        ));
        assert!(matches!(r.mark_published("c1"), Err(Error::NotApproved(_))));
        r.reject("c1", ORA).unwrap();
        assert!(matches!(r.mark_published("c1"), Err(Error::NotApproved(_))));
    }

    #[test]
    fn approvata_si_pubblica_una_volta() {
        let mut r = revisione();
        r.approve("c1", &[Target::Youtube], ORA).unwrap();
        let item = r.ensure_publishable("c1").unwrap();
        assert_eq!(item.decided_at.as_deref(), Some(ORA));
        assert_eq!(item.targets, vec![Target::Youtube]);
        r.mark_published("c1").unwrap();
        assert_eq!(r.item("c1").unwrap().status, ClipStatus::Published);
        // una seconda pubblicazione è rifiutata
        assert!(matches!(r.mark_published("c1"), Err(Error::NotApproved(_))));
        // e dopo la pubblicazione non si torna indietro
        assert!(matches!(
            r.reject("c1", ORA),
            Err(Error::InvalidTransition { .. })
        ));
        assert!(r.set_title("c1", "nuovo").is_err());
    }

    #[test]
    fn si_puo_cambiare_idea_prima_di_pubblicare() {
        let mut r = revisione();
        r.approve("c2", &[Target::Instagram], ORA).unwrap();
        r.reject("c2", ORA).unwrap();
        assert!(r.item("c2").unwrap().targets.is_empty());
        r.approve("c2", &[Target::Youtube, Target::Instagram], ORA)
            .unwrap();
        assert_eq!(r.approved().count(), 1);
    }

    #[test]
    fn modifiche_e_clip_sconosciute() {
        let mut r = revisione();
        r.set_title("c1", "Titolo nuovo").unwrap();
        r.set_description("c1", "Descrizione nuova").unwrap();
        assert_eq!(r.item("c1").unwrap().title.as_deref(), Some("Titolo nuovo"));
        assert_eq!(r.item("c1").unwrap().status, ClipStatus::Proposed);
        assert!(matches!(
            r.approve("c9", &[], ORA),
            Err(Error::ClipNotFound(_))
        ));
    }
}
