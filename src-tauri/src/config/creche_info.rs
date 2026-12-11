/// Rust-side mirror of `src/config/creche-info.ts` (the frontend's
/// centralized crèche identity/config). Generated PDFs are built entirely
/// in Rust and cannot import a `.ts` module, so this is a deliberate,
/// necessary duplication — if this information ever changes, update both
/// files together.
pub(crate) struct CrecheInfo {
    pub name: &'static str,
    pub address_line: &'static str,
    pub city: &'static str,
    pub phones: &'static [&'static str],
    pub email: &'static str,
}

pub(crate) const CRECHE_INFO: CrecheInfo = CrecheInfo {
    name: "Crèche Ali Wa Meriem",
    address_line: "11 Rue Djouhel Boumedien, 1er / 2ème étage, Sidi Bel Abbes",
    city: "Sidi Bel Abbes",
    phones: &["0658718913", "0659841210"],
    email: "aliwameriem@gmail.com",
};

/// Mirrors `CURRENT_SCHOOL_YEAR` in `src/config/creche-info.ts` — a
/// temporary centralized placeholder until a Settings module owns it.
pub(crate) const CURRENT_SCHOOL_YEAR: &str = "2026-2027";
