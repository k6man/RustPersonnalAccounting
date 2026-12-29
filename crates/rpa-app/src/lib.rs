//! Crate applicative partagée entre les UIs TUI (ratatui) et GUI (egui).
//!
//! Contient le worker (thread de chargement/écriture du ledger) et le
//! viewmodel (calculs purs), extraits de `rpa-gui` pour être réutilisables
//! par les deux UIs.

pub mod saisie;
pub mod viewmodel;
pub mod worker;
