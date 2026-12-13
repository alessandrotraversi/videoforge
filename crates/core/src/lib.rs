//! Motore di VideoForge.
//!
//! Questa libreria contiene tutta la logica della pipeline: lavori, passi,
//! formati dei file intermedi e regole di revisione. Non scrive sul terminale
//! e non fa domande all'utente: comunica con valori di ritorno, errori
//! tipizzati ed eventi [`progress::ProgressEvent`]. La CLI e, più avanti,
//! l'app grafica la usano allo stesso modo (ADR 0003).

pub mod clock;
pub mod config;
pub mod error;
pub mod fsutil;
pub mod job;
pub mod media;
pub mod model;
pub mod pipeline;
pub mod progress;
pub mod review;
pub mod select;

pub use error::{Error, Result};

/// Versione del motore, uguale a quella del crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");
