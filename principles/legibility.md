# P-10: Unambiguous Prose and ASD-STE100 Discipline

* **Author:** Sarvex ☠ Jatasra
* **Version:** `0.0.1`
* **Status:** Normative
* **Standard:** ASD-STE100 Issue 9
* **Precedence:** Rank 4 — Human Experience
* **Scope:** ASD-STE100 Issue 9 across docs, specs, ADRs, CLI help, and errors; plain-English gate labels; zero bundled copyrighted dictionary.
* **References:** [Principles Index](./README.md) | [AGENTS.md](../AGENTS.md) | [STE Glossary](../.srx/ste-glossary.toml) | [Sharbh P-15](https://github.com/Tantrh/sharbh/blob/main/principles/legibility.md)

## 1. Normative Rule

Write all Prangri documentation, specifications, ADRs, skills, CLI help text, and error messages in **ASD-STE100 Issue 9** style. Prefer direct facts over marketing language, and pair every internal ID with a plain-English explanation.

* **Sentence limits:** Keep procedural sentences to 20 words and descriptive sentences to 25 words. Use active voice and simple tenses.
* **Controlled vocabulary:** Use one word per meaning. Remove contractions, idioms, filler verbs (`utilize`, `leverage`, `ensure`), and promotional adjectives.
* **Standard headers:** Include `# Title`, `Author`, `Version`, `Status`, and `Standard: ASD-STE100 Issue 9` in every authored Markdown document.
* **IP boundary:** Never commit or bundle copyrighted ASD-STE100 Issue 9 specification text or official ASD dictionary files.
* **Public clarity:** Translate internal gate codes (`G13`, `W2`, `VER-SURF-67`) into plain capability names on public web pages and error outputs. Keep mythology strictly inside origin sections.

## 2. Mechanism and Crate Bindings

* **Owned components (`>= 2`):** `crates/pn-site` (automated header check, banned-token check, unique `<title>` check, and `glossary/` route), `.srx/ste-glossary.toml` (Technical Names and Verbs), and all CLI error formatters in `pn-shell` and `pn-sbc`.

## 3. Enforcement Gates

| Gate | Status | Check |
| :--- | :--- | :--- |
| Standard doc header check across canon | Live (in `pn-site check`) | `crates/pn-site/src/core/verify/content.rs` |
| Unique `<title>` and banned-token checks | Live | `pn-site check --repo .` |
| Plain-English glossary route | Live | `https://prangri.dev/glossary/` |

## 4. Refused Anti-Patterns

* Marketing claims without reproducible evidence (`seamless`, `blazingly fast`, `robust`).
* Leaving unexplained internal IDs in user-facing CLI errors or README hero copy.
* Bundling copyrighted ASD dictionary files inside Git or release archives.

## 5. Trade-Offs and Conflict Precedence

* **Accepted cost:** Controlled prose can feel terse compared to narrative blog posts, and requires discipline during doc edits.
* **Conflict precedence:** Under `M-01`, `P-10` holds Rank 4 and complements `P-04` (honest `Target` vs. `Measured` labeling).

## 6. Cross-References

* [ADR-0005](../adr/0005-namespace-and-governance.md) · [design/workflows.md](../design/workflows.md) · [design/gtm.md](../design/gtm.md)

## 7. Evidence and Limits

| Role | Citation | Tier | Key Finding or Limit |
| :--- | :--- | :--- | :--- |
| Supporting | [Shneiderman (1983)](https://doi.org/10.1109/MC.1983.1654471) | `T1` | Predictable, direct terms reduce cognitive load in interactive engineering interfaces. |
| Supporting | [Engelbart & English (1968)](https://doi.org/10.1145/1476589.1476628) | `T1` | Shared crisp terminology speeds navigation across large knowledge workspaces. |
| Limit | [research/protocol.md](../research/protocol.md) | `T5` | Automated checks catch filler verbs and contractions, not domain-level semantic ambiguity. |
