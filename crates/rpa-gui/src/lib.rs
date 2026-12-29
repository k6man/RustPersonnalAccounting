//! Bibliothèque de l'application « Comptabilité du foyer ».
//!
//! Découpage :
//! - [`viewmodel`] : assemblage **pur** des données affichées (thread worker) ;
//! - [`worker`] : thread worker de rechargement + watcher `notify` ;
//! - [`saisie`] : logique de formulaire de saisie (pur) ;
//! - [`config`] : préférences application ;
//! - [`ui`] : interfaces utilisateur — [`ui::gpui`] (défaut) et [`ui::tui`] (`--tui`).
//!
//! Les deux UIs partagent [`worker`], [`viewmodel`] et [`saisie`] pour la logique métier.

pub mod config;
pub mod saisie;
pub mod ui;
pub mod viewmodel;
pub mod worker;
