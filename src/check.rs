//! The structural rules (V11-V16), as pure functions over `&str`.
//!
//! Each returns the violations it found, empty meaning clean, so a consumer
//! CALLS the rule instead of re-porting it (V7) and the binary is a thin shell
//! over the same code the tests exercise.
//!
//! These are STRUCTURAL. They cannot prove a rewrite preserved meaning, and
//! they are not meant to: what they catch is the dangerous class a byte count
//! cannot see -- a vanished invariant, a citation pointing at nothing, a
//! section that lost its header. That class is what let 88 tasks belong to no
//! milestone while two gates stayed green.
//!
//! Restated here rather than referenced. The first consumer carries a ported
//! copy of these rules today, and T7 deletes it; a rule whose evidence lived
//! only in the copy would lose that evidence with it (V19).

use crate::id::{Id, at_line_start, cells};
use crate::violation::{Fix, Violation};

/// The section LETTER of each entry in `SECTIONS`, in the same order.
///
/// Held alongside rather than read out of the header string: the letter is
/// what the checker matches on now that labels vary across the fleet, and
/// digging it out by character offset would make the position of a word in
/// prose load-bearing.
pub const KINDS: [char; 10] =
    ['G', 'D', 'F', 'N', 'C', 'I', 'R', 'V', 'T', 'B'];

/// The letters the VENDORED `FORMAT.md` defines, at the revision
/// `.format-upstream` pins.
///
/// Held so the EXTENSION set can be COMPUTED -- `KINDS` minus these -- rather
/// than listed a second time (V7). A second list is a thing to forget: the
/// next letter this copy adds would be an extension nothing knew was one,
/// and V40's document would quietly stop describing the format.
///
/// It moves only when the vendored file does, which is the same commit that
/// moves `rev` and `sha256` in `.format-upstream`.
pub const UPSTREAM_KINDS: [char; 7] = ['G', 'C', 'I', 'R', 'V', 'T', 'B'];

/// FORMAT.md fixes the sections and their order, and V39 adds two.
///
/// A SUPERSET of the vendored list, which is the established shape here: V8
/// already splits the vendored reference from the normative `\u{a7}V`, and
/// V13, V14 and V16 have no upstream counterpart either. Forking vendored
/// bytes to carry `\u{a7}F` and `\u{a7}N` would diverge every consumer's
/// copy from upstream to buy nothing, so T26b routes them upstream instead.
///
/// `\u{a7}` is the section sign, written as an escape so this source stays
/// ASCII -- the runtime string is identical either way.
pub const SECTIONS: [&str; 10] = [
    "## \u{a7}G GOAL",
    "## \u{a7}D DESCRIPTION",
    // V39's pair, and they rank HERE rather than at the end: the edges a
    // directory declares are STRUCTURE, so a reader meets them before the
    // constraints that are written in their terms. Optional like every other
    // section (V11) -- a spec that spans no tree carries neither.
    "## \u{a7}F FEDERATION",
    "## \u{a7}N NAV",
    "## \u{a7}C CONSTRAINTS",
    "## \u{a7}I INTERFACES",
    // 4.1.0's addition: optional, and present only if `/research` ran. It
    // needs no rule of its own -- `R1|topic|finding|src` is a pipe row, so
    // V12 and V14 cover it the moment the id grammar knows the letter.
    "## \u{a7}R RESEARCH",
    "## \u{a7}V INVARIANTS",
    "## \u{a7}T TASKS",
    "## \u{a7}B BUGS",
];

/// The word each canonical letter's header must CARRY (V27).
///
/// Singular stems, so `Bugs`, `bug log` and `— Bugs / Known Issues` all
/// satisfy `B` -- the rule is about the concept being NAMED, not about
/// matching a string. Qualifiers may follow freely.
///
/// `nav` is the stem `Nav`, `NAV` and `Navigation` share. `federation` is
/// the whole word rather than a stem, and deliberately: `federated` is an
/// adjective a dozen sections could wear, while the noun names this one
/// thing. V39 fixes both words, so widening either is a spec edit.
pub const CANONICAL_WORDS: [(char, &str); 10] = [
    ('G', "goal"),
    ('D', "description"),
    ('F', "federation"),
    ('N', "nav"),
    ('C', "constraint"),
    ('I', "interface"),
    ('R', "research"),
    ('V', "invariant"),
    ('T', "task"),
    ('B', "bug"),
];

/// The canonical spelling of the SUPERSESSION marker (V41).
///
/// A rule that has been replaced stays in the file -- ids are never reused
/// (V12) and citations to it must still resolve (V13) -- so retirement is a
/// MARK on the line rather than a deletion. This is the word that mark
/// carries, and the parser matches exactly it.
pub const SUPERSEDED_BY: &str = "superseded by";

/// Every marker this format defines beyond the vendored one.
///
/// A section is addressed by its LETTER; a marker is addressed by its WORDS,
/// and both need a canonical spelling for the same reason: two repos writing
/// `[superseded by V2]` and `[dead: see V2]` mean one thing that nothing
/// mechanical can find twice. Held as a list so V40's document renders from
/// what the parser reads rather than from a second copy of it.
pub const MARKERS: [&str; 1] = [SUPERSEDED_BY];

/// Labels that mean the canonical thing under another name.
///
/// AUDITED, one row per entry, and deliberately tiny. A label here is a
/// SYNONYM: the section holds what the letter promises, so the repair is to
/// write the canonical word and keep the old label in a migration note --
/// mechanical, and lossless.
///
/// What is NOT here, and must not be added: `versioning`, `testing` and
/// `build`. Those name DIFFERENT CONCEPTS, and the fleet repos using them for
/// `\u{a7}V`, `\u{a7}T` and `\u{a7}B` mean them literally. No header rewrite
/// can fix that, because the CONTENT has to move to another section, so they
/// fail closed as judgement -- which is what "fails closed" has to mean here:
/// absent from the table is treated as a collision, never as a synonym
/// nobody got round to listing.
pub const SYNONYMS: [(char, &str); 1] = [('I', "surface")];

/// The kinds written as PIPE ROWS, each with exactly four fields.
///
/// `V` is excluded because an invariant is a `V1:` statement rather than a
/// row, and `R` joined `T` and `B` at 4.1.0 for the reason they are here:
/// `R1|topic|finding|src` is the same shape.
///
/// One home rather than a literal in each rule that needs it (V7) -- there
/// are two now, and V42 arrived because the second one had to agree with
/// the first about what a row even is.
pub const ROW_KINDS: [char; 3] = ['T', 'B', 'R'];

/// The kinds that DECLARE an addressable item, in report order.
///
/// `G`, `C` and `I` are prose and bullets with no ids, so they appear in
/// `KINDS` -- which is about section ORDER -- but never here.
pub const ITEM_KINDS: [char; 4] = ['V', 'T', 'B', 'R'];

/// Every id DECLARED in the text, of one kind, in the order they appear.
#[must_use]
pub fn declared(text: &str, kind: char) -> Vec<Id> {
    declared_at(text, kind)
        .into_iter()
        .map(|(_, id)| id)
        .collect()
}

/// The same, each with its 1-based line, so a violation can say WHERE.
#[must_use]
pub fn declared_at(text: &str, kind: char) -> Vec<(usize, Id)> {
    text.lines()
        .enumerate()
        .filter_map(|(i, l)| Some((i.saturating_add(1), at_line_start(l)?)))
        .filter(|(_, id)| id.kind == kind)
        .collect()
}

/// Every `V<n>` CITED -- that is, mentioned OUTSIDE backticks (V13).
///
/// Inside backticks it is a literal: `grep V47` is an example command, and
/// `itok's V82` is another repo's namespace, which V19 requires be written
/// exactly that way. Both were reported as dangling citations on this
/// checker's first real run (B3), and the rule's own illustration of a
/// dangling reference was among them.
///
/// The boundary is READ OFF the format rather than invented here: FORMAT.md
/// already reserves backticks for verbatim text. A boundary invented in the
/// checker is one the next consumer re-derives differently.
///
/// Splitting on non-alphanumerics rather than whitespace, so `(V21,V22)` and
/// `V13.` are found: a citation is rarely followed by a space.
#[must_use]
pub fn cited(text: &str) -> Vec<String> {
    outside_backticks(text)
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '/')
        // `microlith/V14` is another repo's; `V104/V105` is two of ours (B45).
        .filter(|t| !names_a_repo(t))
        .flat_map(|t| t.split('/'))
        .filter(|t| is_invariant_ref(t))
        .map(str::to_owned)
        .collect()
}

/// Every citation with the 1-based line it appears on.
///
/// Per-line rather than whole-file, so a dangling reference can be pointed
/// at. The backtick boundary (V13) is applied line by line, which is a
/// deliberate narrowing: a code span never legitimately spans a line here,
/// and scoping it per line stops one stray backtick suppressing citations
/// for the rest of the file.
#[must_use]
pub fn cited_at(text: &str) -> Vec<(usize, String)> {
    text.lines()
        .enumerate()
        .flat_map(|(i, line)| {
            cited(line)
                .into_iter()
                .map(move |c| (i.saturating_add(1), c))
        })
        .collect()
}

/// The text with every backticked span removed.
///
/// An unclosed backtick swallows the rest of the text, which is the safe
/// direction: it can only SUPPRESS citations, never invent one, so the
/// failure is a check that misses rather than a check that lies.
#[must_use]
pub fn outside_backticks(text: &str) -> String {
    text.split('`').step_by(2).collect::<Vec<_>>().join(" ")
}

/// Does a slash token name ANOTHER repository? Its first segment is a repo
/// name, and repo names here are lowercase (`microlith`, `sherd`, `itok`).
/// Anything else before the slash -- an id (`V104/V105`, `C5a/V2`), an
/// acronym (`EMA/V203`), or nothing at all once a backticked span is cut
/// out (`` `nix:V15`/V20 ``) -- leaves a list of OUR ids (B45).
fn names_a_repo(token: &str) -> bool {
    token.contains('/')
        && token.chars().next().is_some_and(|c| c.is_ascii_lowercase())
}

fn is_invariant_ref(token: &str) -> bool {
    let Some(rest) = token.strip_prefix('V') else {
        return false;
    };
    let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
    digits > 0 && rest[digits..].chars().all(|c| c.is_ascii_alphabetic())
}

fn is_row_ref(token: &str) -> bool {
    let mut chars = token.chars();
    if !matches!(chars.next(), Some('V' | 'T' | 'B')) {
        return false;
    }
    let digits = chars.by_ref().take_while(|c| c.is_ascii_digit()).count();
    digits > 0 && chars.all(|c| c.is_ascii_alphanumeric())
}

/// V11: sections are ORDERED, and no item outlives its header.
///
/// ABSENCE IS LEGAL. This demanded all six until the corpus was measured:
/// across 51 fleet specs only 41 carry `\u{a7}G` and 46 carry `\u{a7}T`, and
/// FORMAT.md 4.1.0 says a section may be absent but is never reordered. The
/// old rule rejected specs that were legal, which is the shape B4 named --
/// a rule generalised from n=2 without measuring.
///
/// What the old rule was FOR survives as `orphaned_items`. "A lost header
/// silently unnames every item under it" is a real failure, but presence was
/// the wrong test for it: a spec with no tasks needs no `\u{a7}T`, while a
/// spec with `T1|` rows and no `\u{a7}T` has exactly the defect. Dropping
/// presence without that replacement would leave V11 unable to catch the one
/// thing it was written for.
///
/// UNKNOWN letters are tolerated -- `\u{a7}D`, `\u{a7}E`, `\u{a7}O`,
/// `\u{a7}P` and `\u{a7}X` are all in fleet use. Only the KNOWN letters are
/// ordered against each other; an extension between them is not the
/// checker's business. `\u{a7}F` and `\u{a7}N` left that list when V39
/// claimed them: tolerance is exactly what would have let a second reader
/// spend either letter on a different concept.
///
/// Document-scoped: a missing header has no line to point at, and pointing
/// at where it OUGHT to be would be a guess dressed as a fact.
#[must_use]
pub fn sections_ordered(text: &str) -> Vec<Violation> {
    let mut out = misplaced(&present(text));
    out.extend(orphaned_items(text));
    out
}

/// Every section that IS here, as `(position, canonical rank)`, in the order
/// a reader meets them.
fn present(text: &str) -> Vec<(usize, usize)> {
    let mut found: Vec<(usize, usize)> = KINDS
        .into_iter()
        .enumerate()
        .filter_map(|(rank, kind)| Some((section_at(text, kind)?, rank)))
        .collect();
    found.sort_unstable();
    found
}

/// The sections whose canonical rank goes BACKWARDS as you read down.
///
/// Walking in reading order and blaming the section that arrives too late is
/// what keeps the message honest. The old scan walked in CANONICAL order and
/// compared positions, so a single section placed at the end made every
/// section before it look early. One fleet spec carries `\u{a7}R` after
/// `\u{a7}B`, and that single misplacement was reported as THREE -- against
/// `\u{a7}V`, `\u{a7}T` and `\u{a7}B`, none of which had moved.
///
/// Third time this shape has cost something (B8, B9): a rule that is right
/// about WHETHER and wrong about WHICH sends every reader to the wrong line.
fn misplaced(found: &[(usize, usize)]) -> Vec<Violation> {
    let mut out = Vec::new();
    let mut highest = 0usize;
    for (_, rank) in found {
        match SECTIONS.get(*rank) {
            Some(header) if *rank < highest => {
                out.push(misordered_section(header))
            }
            _ => highest = *rank,
        }
    }
    out
}

/// Where `## \u{a7}<kind>` starts, whatever LABEL follows it.
///
/// Label-agnostic on purpose. Only 16 of 51 fleet specs spell the header
/// exactly as `SECTIONS` does; 9 write `## \u{a7}V Invariants` and 7 write
/// `## \u{a7}V — Invariants`. Matching the full string reported those as a
/// MISSING section while the section sat right there -- B8's defect again,
/// a true rule delivering a false message.
///
/// So V11 asks only whether the section EXISTS and where. Whether its label
/// carries the canonical word is a separate rule with a separate remedy
/// (T17), and keeping them apart is what lets each say something true.
fn section_at(text: &str, kind: char) -> Option<usize> {
    let mut at = 0usize;
    for line in text.split_inclusive('\n') {
        if is_header_for(line, kind) {
            return Some(at);
        }
        at = at.saturating_add(line.len());
    }
    None
}

/// `## \u{a7}V`, `## \u{a7}V INVARIANTS`, `## \u{a7}V — Invariants` -- yes.
/// `## \u{a7}T55-PLAN` -- no: the letter must not run into a word or digit,
/// or a section id in a heading would read as the section itself.
#[must_use]
pub fn is_header_for(line: &str, kind: char) -> bool {
    let Some(rest) = line.strip_prefix("## \u{a7}") else {
        return false;
    };
    let mut chars = rest.chars();
    chars.next() == Some(kind)
        && chars.next().is_none_or(|c| !c.is_ascii_alphanumeric())
}

/// The canonical header an id of this kind belongs under.
fn header_for(kind: char) -> Option<&'static str> {
    KINDS
        .into_iter()
        .zip(SECTIONS)
        .find(|(k, _)| *k == kind)
        .map(|(_, h)| h)
}

/// V11's evidence, kept after presence was dropped: items whose section
/// header is GONE.
///
/// This is the failure the old presence check was really guarding, and it is
/// strictly narrower -- it fires only when there is something to unname.
fn orphaned_items(text: &str) -> Vec<Violation> {
    let mut out = Vec::new();
    for kind in ITEM_KINDS {
        let Some(header) = header_for(kind) else {
            continue;
        };
        if section_at(text, kind).is_some() {
            continue;
        }
        if let Some((line, _)) = declared_at(text, kind).first() {
            out.push(orphaned_item(kind, header).at(*line));
        }
    }
    out
}

fn orphaned_item(kind: char, header: &str) -> Violation {
    Violation::new("V11", format!("`{kind}` items with no `{header}`"))
        .why("a lost header silently unnames every item under it")
        .try_(
            Fix::Mechanical,
            format!("add `{header}` in FORMAT.md order"),
        )
}

fn misordered_section(header: &str) -> Violation {
    Violation::new("V11", format!("`{header}` is out of order"))
        .why("every §S.n address is read against the section order")
        .try_(Fix::Mechanical, "move the section into FORMAT.md order")
}

/// V27: a canonical LETTER carries its canonical MEANING.
///
/// The header must contain the canonical word; qualifiers may follow freely.
/// FORMAT.md's ADDRESSING promises ZERO AMBIGUITY -- `\u{a7}V.2` has to mean
/// the same kind of thing in every repo, or a citation that travels resolves
/// to a different concept. A repo where `\u{a7}V` holds version pinning has
/// broken that for everyone else, silently.
///
/// V11 asks only whether the section is THERE; this asks what it is called.
/// Splitting them is what lets each say something true: before T15 the two
/// were one rule, and a title-cased header was reported as a MISSING section.
///
/// LOW NOISE, measured before it was written: 236 of 261 canonical-letter
/// headers across the fleet already carry the word. The 25 that do not split
/// two ways, and the fix classification is where that split lives -- see
/// `SYNONYMS`. This is why the table has a runner today rather than waiting
/// for `migrate`: it decides what an agent may apply unattended.
#[must_use]
pub fn labels_canonical(text: &str) -> Vec<Violation> {
    text.lines()
        .enumerate()
        .flat_map(|(i, line)| {
            mislabelled(line).map(|v| v.at(i.saturating_add(1)))
        })
        .collect()
}

/// The violation this header carries, if any.
fn mislabelled(line: &str) -> Option<Violation> {
    let (kind, word) = CANONICAL_WORDS
        .into_iter()
        .find(|(kind, _)| is_header_for(line, *kind))?;
    let label = label_of(line, kind).to_lowercase();
    if label.contains(word) {
        return None;
    }
    Some(wrong_label(kind, word, &label))
}

/// Everything after `## \u{a7}X` -- the label, whatever it is.
///
/// Shared with `migrate`, which decides what to do about it (V7).
#[must_use]
pub fn label_of(line: &str, kind: char) -> &str {
    line.trim_end()
        .strip_prefix("## \u{a7}")
        .and_then(|r| r.get(kind.len_utf8()..))
        .unwrap_or("")
        .trim()
}

fn wrong_label(kind: char, word: &str, label: &str) -> Violation {
    let (fix, how) = repair(kind, word, label);
    Violation::new("V27", format!("`\u{a7}{kind}` is not named `{word}`"))
        .why("a citation that travels resolves to a different concept")
        .try_(fix, how)
}

/// What can be done about this label, and whether a tool may do it alone.
///
/// V27's whole judgement lives here rather than in the rule, which is why
/// `SYNONYMS` needs no `migrate` to justify its existence: this decides what
/// an agent may apply unattended, today.
fn repair(kind: char, word: &str, label: &str) -> (Fix, String) {
    if label.is_empty() {
        return (Fix::Mechanical, format!("name it `{word}`"));
    }
    if is_synonym(kind, label) {
        let how =
            format!("say `{word}`, keeping `{label}` as a migration note");
        return (Fix::Mechanical, how);
    }
    let how = format!(
        "`{label}` names a DIFFERENT concept, so the CONTENT must move; \
         no header rewrite can do that"
    );
    (Fix::Judgment, how)
}

fn is_synonym(kind: char, label: &str) -> bool {
    SYNONYMS
        .into_iter()
        .any(|(k, syn)| k == kind && label.contains(syn))
}

/// V12: ids are UNIQUE and never reused; a GAP is fine.
#[must_use]
pub fn ids_unique(text: &str) -> Vec<Violation> {
    let mut out = Vec::new();
    for kind in ITEM_KINDS {
        let mut seen: Vec<String> = Vec::new();
        for (line, id) in declared_at(text, kind) {
            let label = id.label();
            if seen.contains(&label) {
                out.push(duplicate_id(&label).at(line));
            }
            seen.push(label);
        }
    }
    out
}

fn duplicate_id(label: &str) -> Violation {
    Violation::new("V12", format!("`{label}` is declared twice"))
        .why("a reused id silently redirects every citation to the old meaning")
        .try_(
            Fix::Judgment,
            "decide which declaration keeps the id, then renumber the OTHER \
             to the next free one; a gap costs nothing, a wrong choice \
             redirects every citation (B2)",
        )
}

/// V13: every citation RESOLVES; a citation is a `V<n>` outside backticks.
#[must_use]
pub fn citations_resolve(text: &str) -> Vec<Violation> {
    let known: Vec<String> =
        declared(text, 'V').iter().map(Id::label).collect();
    let mut seen: Vec<String> = Vec::new();
    let mut out = Vec::new();
    let lines: Vec<&str> = text.lines().collect();
    let nodes = federated_with(text);
    for (line, cite) in cited_at(text) {
        if known.contains(&cite) || seen.contains(&cite) {
            continue;
        }
        seen.push(cite.clone());
        out.push(unresolved(&lines, (line, &cite), &nodes));
    }
    out.extend(other_cites_resolve(text, &nodes));
    out
}

/// The `C<n>`, `T<n>` and `I.<label>` citations in a `\u{a7}T` row's cites
/// column that name nothing declared (V13).
///
/// SCOPED to the cites column: in prose `C1` and `T1` are as often a word or
/// another repo's id as a citation, while the column is a list of references
/// by construction. `C` ids are declared as `C1:` bullets, `T` ids as rows,
/// and an `I.` label is the KIND of an `\u{a7}I` entry (`- cmd: ...`).
fn other_cites_resolve(text: &str, nodes: &[String]) -> Vec<Violation> {
    let known = Known::of(text);
    let mut seen: Vec<String> = Vec::new();
    task_cites(text)
        .into_iter()
        .flat_map(|(line, cell)| {
            cite_tokens(&cell).into_iter().map(move |t| (line, t))
        })
        .filter(|(_, t)| known.dangles(t))
        .filter(|(_, t)| first_seen(&mut seen, t))
        .map(|(line, t)| dangling(&t, false, nodes).at(line))
        .collect()
}

/// True the first time a token is offered, so one typo is one finding.
fn first_seen(seen: &mut Vec<String>, tok: &str) -> bool {
    let new = !seen.iter().any(|s| s == tok);
    if new {
        seen.push(tok.to_owned());
    }
    new
}

/// What the spec DECLARES that a cites cell can point at besides a `V`.
struct Known {
    constraints: Vec<String>,
    tasks: Vec<String>,
    kinds: Vec<String>,
}

impl Known {
    fn of(text: &str) -> Self {
        Self {
            constraints: lines_in(text, 'C')
                .into_iter()
                .filter_map(entry_head)
                .filter(|h| is_ref(h, 'C'))
                .map(str::to_owned)
                .collect(),
            tasks: declared(text, 'T').iter().map(Id::label).collect(),
            kinds: lines_in(text, 'I')
                .into_iter()
                .filter_map(entry_head)
                .filter(|h| h.chars().all(is_kind_char))
                .map(str::to_owned)
                .collect(),
        }
    }

    /// Is this token a `C`, `T` or `I.` citation that resolves to nothing?
    /// Any other token is not this rule's business.
    fn dangles(&self, tok: &str) -> bool {
        if let Some(label) = tok.strip_prefix("I.") {
            return !self.kinds.iter().any(|k| k == label);
        }
        let pool = if is_ref(tok, 'C') {
            &self.constraints
        } else if is_ref(tok, 'T') {
            &self.tasks
        } else {
            return false;
        };
        !pool.iter().any(|d| d == tok)
    }
}

fn is_kind_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '-'
}

/// The cites cell of every `\u{a7}T` row, with its 1-based line.
fn task_cites(text: &str) -> Vec<(usize, String)> {
    let mut section = ' ';
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        section = section_of(line).unwrap_or(section);
        if let Some(cell) = cites_cell(line).filter(|_| section == 'T') {
            out.push((i.saturating_add(1), cell));
        }
    }
    out
}

fn cites_cell(line: &str) -> Option<String> {
    at_line_start(line).filter(|id| id.kind == 'T')?;
    let cells = crate::id::cells(line.trim_end());
    cells.get(3).map(|c| (*c).to_owned())
}

/// The reference-shaped tokens of a cell, outside backticks.
fn cite_tokens(cell: &str) -> Vec<String> {
    outside_backticks(cell)
        .split(|c: char| !c.is_ascii_alphanumeric() && c != '.')
        .map(str::to_owned)
        .collect()
}

/// `C8b`, `T12`: the section letter, digits, then an optional lowercase suffix.
fn is_ref(token: &str, kind: char) -> bool {
    let rest = token.strip_prefix(kind).unwrap_or("");
    let digits = rest.chars().take_while(char::is_ascii_digit).count();
    digits > 0 && rest.chars().skip(digits).all(|c| c.is_ascii_lowercase())
}

/// The lines under the section whose letter is `kind`, headers excluded.
fn lines_in(text: &str, kind: char) -> Vec<&str> {
    let mut section = ' ';
    let mut out = Vec::new();
    for line in text.lines() {
        match section_of(line) {
            Some(k) => section = k,
            None if section == kind => out.push(line),
            None => {}
        }
    }
    out
}

/// The word before the first colon of an entry, past one bullet marker:
/// `C1` in `- C1: text`, `cmd` in `- cmd: text`.
fn entry_head(line: &str) -> Option<&str> {
    let body = ["- ", "* ", "+ "]
        .iter()
        .find_map(|m| line.strip_prefix(m))
        .unwrap_or(line);
    body.split_once(':').map(|(head, _)| head.trim())
}

/// One dangling citation, with the two facts that choose its repair: does
/// the LINE name a neighbouring spec, and does the FILE declare any.
fn unresolved(
    lines: &[&str],
    at: (usize, &str),
    nodes: &[String],
) -> Violation {
    let (line, cite) = at;
    let crossing = lines
        .get(line.saturating_sub(1))
        .is_some_and(|l| names_a_spec_file(l));
    dangling(cite, crossing, nodes).at(line)
}

/// The neighbouring nodes this spec DECLARES, in file order (V50).
///
/// `§F` names the children a directory owns (`dir|owns|⊥owns|tokens`) and
/// `§N` the neighbours it reaches (`rel|path|lens`), so between them the file
/// says which OTHER namespaces exist -- without reading one of them, which a
/// pure function over one `&str` cannot do and should not pretend to.
///
/// FURNITURE is dropped by VALUE rather than by position: the header row's
/// own words, the `-` empty cell FORMAT.md defines, and `.` for a node
/// naming itself. A cell carrying a space is prose rather than a path, which
/// is what `§N`'s `lens` column holds.
#[must_use]
pub fn federated_with(text: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut section = ' ';
    for line in text.lines() {
        if let Some(k) = section_of(line) {
            section = k;
        }
        let Some(node) = edge(line, section) else {
            continue;
        };
        if !out.contains(&node) {
            out.push(node);
        }
    }
    out
}

/// The node this row names: `§F`'s first cell, `§N`'s second.
fn edge(line: &str, section: char) -> Option<String> {
    let at = match section {
        'F' => 0,
        'N' => 1,
        _ => return None,
    };
    let cell = crate::id::cells(line.trim_end()).get(at)?.trim().to_owned();
    let furniture =
        ["dir", "rel", "path", "lens", "owns", "-", ".", ""].contains(&&*cell);
    (!furniture && !cell.contains(' ')).then_some(cell)
}

/// Whether this line names ANOTHER spec file, outside backticks.
///
/// The signal that a bare id on it is probably not ours. `\u{a7}F` exists to
/// name neighbouring specs, so this is where the mistake lives -- but the
/// test is the LINE rather than the section, because the same sentence is
/// written in prose elsewhere and is wrong there for the same reason.
///
/// A PATH, not any mention of a `.md` file. `V8: **FORMAT.md ships
/// verbatim.** see V9` names a file and cites nothing across an edge, and
/// it was getting the cross-file repair ranked FIRST, where it is exactly
/// the wrong advice. A neighbour is reached by a path, so the token has to
/// carry a separator.
fn names_a_spec_file(line: &str) -> bool {
    outside_backticks(line)
        .split_whitespace()
        .any(|token| token.contains('/') && token.contains(".md"))
}

/// V13's report, with a THIRD direction when the line names another spec.
///
/// B26: `\u{a7}F` made cross-file references an ordinary thing to write, and
/// on `- down: worker/SPEC.md V2` this rule said `V2` is cited but never
/// declared -- true -- and then offered two fixes that are both WRONG here.
/// The rule was right about WHETHER and useless about WHICH, which is B8 and
/// B9's shape a third time, arriving in the one section this branch added
/// for naming other files.
///
/// The remedy is B3's, already the format's: backticks are verbatim, so a
/// qualified id written in them is a literal rather than a citation, exactly
/// as V19 requires for an id that crosses a namespace. Ranked FIRST when the
/// line names a file, because there it is the likeliest fix -- and offered
/// as JUDGEMENT, since only a reader knows whether `V2` is a rule elsewhere
/// or one missing here.
fn dangling(cite: &str, crossing: bool, nodes: &[String]) -> Violation {
    let v = Violation::new(
        "V13",
        format!("`{cite}` is cited but never declared"),
    )
    .why("a dangling reference reads as authoritative, so nobody follows it");
    let v = match elsewhere(cite, crossing, nodes) {
        Some(repair) => v.try_(Fix::Judgment, repair),
        None => v,
    };
    v.try_(Fix::Judgment, "point it at the rule that was meant")
        .try_(
            Fix::Judgment,
            format!("declare {cite}, if the rule is real but missing"),
        )
}

/// The repair for an id that probably belongs to ANOTHER namespace, if this
/// file gives any reason to think one exists.
///
/// The LINE naming a neighbour outranks the FILE declaring edges: a line
/// that names `worker/SPEC.md` says which node it means, and the `§F` list
/// only says which nodes there are.
fn elsewhere(cite: &str, crossing: bool, nodes: &[String]) -> Option<String> {
    if crossing {
        return Some(cross_file_repair(cite));
    }
    Some(federated_repair(cite, nodes.first()?, nodes))
}

/// V50: the repair for a spec that DECLARES edges, whatever the line says.
///
/// B26 added the cross-file direction for a line that NAMES a neighbouring
/// spec, which is right for a `§F` row and misses the ordinary case: in a
/// federated node the edge is declared once in `§F` and the citation is
/// plain prose ten lines down. The reader who reported it got two judgments
/// that both pointed the wrong way -- "point it at the rule that was meant"
/// already was, and "declare it" would duplicate an id another node owns,
/// which is the one thing V12 forbids (B40).
///
/// NAMES THE CANDIDATES, since the file already lists them. Resolving WHICH
/// node declares the rule needs the other files, which is out of scope for a
/// check over one `&str` -- so this narrows the hunt rather than ending it,
/// and says which it is doing.
fn federated_repair(cite: &str, first: &str, nodes: &[String]) -> String {
    let named: Vec<&str> = nodes.iter().take(3).map(String::as_str).collect();
    format!(
        "this spec federates with {} -- if `{cite}` is a rule of one of \
         them, write it in backticks as `{first}:{cite}` (V19, \u{a7}F)",
        named.join(", ")
    )
}

fn cross_file_repair(cite: &str) -> String {
    format!(
        "this line names another spec: if `{cite}` is ITS rule, write the \
         reference in backticks -- a bare id is read against THIS file (V19)"
    )
}

/// V42: a row's LITERAL pipe is escaped, so the row splits into its four
/// fields and no others.
///
/// `id|status|text|cites` is positional, so an unescaped `|` in the TEXT
/// does not break the row -- it silently moves the boundary. The last field
/// stops being citations and becomes a fragment of prose, and every reader
/// downstream believes it: `mth tasks --format json` is the contract a
/// consumer parses (M11), and it was emitting a sentence where a caller
/// expected `["V6","V10","V18"]`.
///
/// FORMAT.md's cell rule is `literal | -> escape as \|`, unconditional --
/// "Backticks OK" permits backticks in a cell, it does not exempt them. So
/// a row showing a pipe-table example inside backticks must escape it, and
/// ours did not.
///
/// B29, and B15's shape a second time: a check that passes on a file it
/// could not parse. `check` was green on all eight of our own malformed
/// rows, because every other rule reads the text rather than the fields.
///
/// MEASURED BY THE SWEEP, not by hand: 32 rows in 10 of 256 distinct fleet
/// specs -- 1.4% -- and it turns SEVEN clean specs red, 114 to 107. That
/// second number is the one a consumer pays, and it is stated beside the row
/// count that flatters it (§G).
///
/// The first figure written here read "40 of 2,289 rows over 259 specs". It
/// was hand-counted with a throwaway script, and it counted our own eight
/// malformed rows before they were repaired -- so it described a corpus that
/// no longer exists. `SPEC.md` retracted it and this copy did not, which is
/// the whole reason a number belongs in one place.
#[must_use]
pub fn rows_escape_pipes(text: &str) -> Vec<Violation> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let id = at_line_start(line)?;
            ROW_KINDS.contains(&id.kind).then_some(())?;
            // PIPE DIALECT ONLY. The id grammar also admits `T1: text`, and
            // a colon declaration is not a four-field row -- it has no
            // fields at all. Judging one counts zero pipes and reports a
            // row that was never written as a row: 76 findings across 5
            // fleet specs, on a dialect the format allows.
            (id.terminator == '|').then_some(())?;
            let found = unescaped_pipes(line);
            (found != 3).then(|| {
                split_wrongly(&id.label(), found).at(i.saturating_add(1))
            })
        })
        .collect()
}

/// How many `|` in this line are STRUCTURAL -- that is, not escaped.
///
/// Asked of the SPLITTER rather than counted again here. This carried its own
/// escape toggle, a second reading of one rule (V7) inside the crate that
/// exists to end exactly that; it happened to agree with `cells`, which is
/// the reason nothing caught it and not a reason to keep it. A field count
/// is one more than the boundaries between the fields.
fn unescaped_pipes(line: &str) -> usize {
    cells(line).len().saturating_sub(1)
}

/// BOTH directions, because the rule is "four fields", not "not too many".
///
/// Too FEW was unreported until a review asked: the message already said
/// "not 4" and the rule already said "its 4 fields & no others", while the
/// guard only counted upward. A row missing its last field emits an empty
/// `cites`, which reads exactly like a row that cites nothing -- the same
/// indistinguishability B29 was filed for, from the other side.
///
/// MEASURED before widening: 0 of 2,294 fleet rows carry too few, so this
/// half costs nobody anything today. It is here for the row written
/// tomorrow.
fn split_wrongly(label: &str, found: usize) -> Violation {
    let fields = found.saturating_add(1);
    let v = Violation::new(
        "V42",
        format!("`{label}` splits into {fields} fields, not 4"),
    );
    if found < 3 {
        return too_few(v);
    }
    v.why("the last field stops being citations and becomes prose")
        .try_(
            Fix::Mechanical,
            "escape the literal pipes as `\\|` -- the first two and the last \
             are the row's own",
        )
        .try_(Fix::Judgment, "or reword the text so it carries no pipe")
}

/// A row that STOPS EARLY: the missing field reads as an empty one.
fn too_few(v: Violation) -> Violation {
    v.why("a missing field reads exactly like an empty one")
        .try_(Fix::Judgment, "add the missing field; `-` if it is empty")
}

/// V41: a SUPERSESSION marker points at LIVE law.
///
/// `V3: **an old rule.** [superseded by V9]` retires V3 without deleting it,
/// because deleting would free the id (V12) and strand every citation (V13).
/// The mark is what lets a reader -- and `derive` -- tell a RETIRED rule
/// from one nobody has cited yet.
///
/// Three ways it can lie, none of which V13 can see, because a citation that
/// RESOLVES is all V13 asks:
///
/// * SELF -- `V3 [superseded by V3]` retires nothing and reads as retired.
/// * DEAD WINNER -- the rule named is itself superseded, so a reader
///   following the pointer arrives at law that is also not in force. The
///   chain has a live end; the mark must name it.
/// * DANGLING -- caught by V13 already, and deliberately not restated here
///   (V7): two rules reporting one defect send two people to one line.
#[must_use]
pub fn supersessions_resolve(text: &str) -> Vec<Violation> {
    let retired = retired(text);
    let mut out = Vec::new();
    for (line, id, winners) in supersessions(text) {
        for winner in winners {
            out.extend(bad_winner(&id, &winner, &retired).map(|v| v.at(line)));
        }
    }
    out
}

/// The violation this winner carries, if any.
fn bad_winner(id: &str, winner: &str, retired: &[String]) -> Option<Violation> {
    if winner == id {
        return Some(supersedes_itself(id));
    }
    retired
        .contains(&winner.to_owned())
        .then(|| winner_is_retired(id, winner))
}

/// Every `V` id whose own line carries the marker -- the RETIRED set.
///
/// Shared with `derive`, which asks the same question for a different reason:
/// a retired rule is not an orphan (V7 -- one reading of the mark, not two).
#[must_use]
pub fn retired(text: &str) -> Vec<String> {
    supersessions(text)
        .into_iter()
        .map(|(_, id, _)| id)
        .collect()
}

/// One retirement: where it is written, which rule it retires, and which
/// rules it names as the replacement.
pub(crate) type Retirement = (usize, String, Vec<String>);

/// Each marked line as `(line, the id it declares, the ids it names)`.
///
/// Only a `\u{a7}V` DECLARATION can be superseded: the mark says a rule is no
/// longer in force, and a task or a bug row is not a rule. A marker anywhere
/// else is ordinary prose this says nothing about.
pub(crate) fn supersessions(text: &str) -> Vec<Retirement> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let id = at_line_start(line).filter(|id| id.kind == 'V')?;
            let winners = marked(line);
            (!winners.is_empty())
                .then(|| (i.saturating_add(1), id.label(), winners))
        })
        .collect()
}

/// The ids inside this line's `[superseded by ...]`, if it carries one.
///
/// MANY winners, not one: measured in the fleet as `superseded by V17, V18`
/// -- one rule replaced by a pair is the ordinary case when a rule is split,
/// and a grammar that allowed only one would send that author back to prose.
///
/// Read OUTSIDE backticks, reusing V13's own boundary (V7): a marker shown
/// as an example in `code` is a literal, exactly as a citation there is.
/// The OPENING BRACKET is part of the marker, not decoration around it.
///
/// B30: this matched the words alone, so `V6 was superseded by V7 [B14].`
/// -- ordinary prose with a bracket anywhere after it -- parsed as a mark
/// naming `V7`, and V41 reported V7 as superseded by itself. The rule
/// written to stay quiet on the prose the fleet already writes was loud on
/// exactly that, which is the failure its own companion test claims to
/// prevent: that test used prose with NO `]`, the one prose shape that
/// happened to be safe.
pub(crate) fn marked(line: &str) -> Vec<String> {
    let bare = outside_backticks(line);
    let opening = format!("[{SUPERSEDED_BY}");
    let Some((_, rest)) = bare.split_once(opening.as_str()) else {
        return Vec::new();
    };
    let Some((inside, _)) = rest.split_once(']') else {
        return Vec::new();
    };
    inside
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| is_row_ref(t))
        .map(str::to_owned)
        .collect()
}

fn supersedes_itself(id: &str) -> Violation {
    Violation::new("V41", format!("`{id}` is superseded by itself"))
        .why("a rule that retires itself leaves no law in force")
        .try_(
            Fix::Judgment,
            "name the rule that REPLACED it, or drop the mark",
        )
}

fn winner_is_retired(id: &str, winner: &str) -> Violation {
    Violation::new("V41", format!("`{id}` points at `{winner}`, retired too"))
        .why("a reader following the mark arrives at law that is also dead")
        .try_(
            Fix::Mechanical,
            format!("retag `{id}` to whatever superseded `{winner}`"),
        )
}

/// One section whose declarations this build cannot read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Unread {
    /// The section letter the unread declarations sit under.
    pub kind: char,
    /// The 1-based line of the first one.
    pub line: usize,
    /// How many there are.
    pub count: usize,
}

/// V49: declarations written in a DIALECT are COUNTED, never silence.
///
/// A `| T1 | x | task | - |` row is a markdown table, and FORMAT.md's §T is a
/// BARE pipe table, so the id grammar never sees it. B15 measured what that
/// costs: 21 fleet specs write §T that way, 1,227 rows, and 16 of them PASSED
/// `check` while their whole task section was invisible.
///
/// The reading is `migrate`'s, called rather than restated (V7): a line this
/// counts is exactly a line `migrate` would convert. The two answers cannot
/// drift, because there is one of them.
///
/// ONE finding per SECTION, not per row, and that is the rule working rather
/// than a rounding: V15 fired once per row on a spec that had declined an
/// optional feature and was, in its own words, a check too loud to read. A
/// section naming its count and its fix is one line somebody acts on.
#[must_use]
pub fn unread_rows(text: &str) -> Vec<Unread> {
    let mut out: Vec<Unread> = Vec::new();
    let mut at = (' ', false);
    for (i, line) in text.lines().enumerate() {
        tally_one(&mut out, &mut at, i.saturating_add(1), line);
    }
    out
}

/// One line, with the section and fence state it is read in -- `migrate`'s
/// own bookkeeping, so a line counted here is one the rewrite would reach.
fn tally_one(
    out: &mut Vec<Unread>,
    at: &mut (char, bool),
    line_no: usize,
    line: &str,
) {
    let (section, fenced) = at;
    if crate::format::is_fence(line) {
        *fenced = !*fenced;
        return;
    }
    if let Some(k) = section_of(line) {
        *section = k;
    }
    if !*fenced && crate::migrate::dialect(line.trim_end(), *section).is_some()
    {
        count_one(out, *section, line_no);
    }
}

/// This line, folded into its section's tally.
fn count_one(out: &mut Vec<Unread>, kind: char, line: usize) {
    match out.iter_mut().find(|u| u.kind == kind) {
        Some(seen) => seen.count = seen.count.saturating_add(1),
        None => out.push(Unread {
            kind,
            line,
            count: 1,
        }),
    }
}

/// The section a header opens, if it opens one.
fn section_of(line: &str) -> Option<char> {
    KINDS.into_iter().find(|k| is_header_for(line, *k))
}

/// V49 as findings: one per section, each naming the one action that fixes it.
#[must_use]
pub fn rows_are_readable(text: &str) -> Vec<Violation> {
    unread_rows(text).into_iter().map(unread).collect()
}

fn unread(u: Unread) -> Violation {
    let what = if u.count == 1 {
        "declaration"
    } else {
        "declarations"
    };
    Violation::new(
        "V49",
        format!("\u{a7}{} holds {} {what} in a DIALECT this build cannot read", u.kind, u.count),
    )
    .why("an unread declaration is not an absent one, and every verb reports it as absent")
    .try_(
        Fix::Mechanical,
        "run `mth migrate <path>` -- the rows convert to the canonical form",
    )
    .at(u.line)
}

/// V14: rows appear in SORTED id order, and a suffixed id RIDES its base.
#[must_use]
pub fn rows_sorted(text: &str) -> Vec<Violation> {
    let mut out = Vec::new();
    // ROW kinds -- the pipe-table sections. `V` is excluded because an
    // invariant is a `V1:` statement, not a row, and `R` joined them with
    // 4.1.0 for the same reason `T` and `B` are here: `R1|topic|finding|src`.
    for kind in ROW_KINDS {
        let rows = declared_at(text, kind);
        for pair in rows.windows(2) {
            match (pair.first(), pair.get(1)) {
                (Some(a), Some(b)) if b.1.sort_key() < a.1.sort_key() => {
                    out.push(unsorted(&b.1.label(), &a.1.label()).at(b.0));
                }
                _ => continue,
            }
        }
    }
    out
}

fn unsorted(row: &str, after: &str) -> Violation {
    Violation::new("V14", format!("`{row}` sorts before `{after}` above it"))
        .why("an out-of-order block renders identically to a sorted one")
        .try_(
            Fix::Mechanical,
            "move the row into id order; a suffixed id rides its base",
        )
}

/// V15: every task belongs to EXACTLY ONE milestone -- WHERE MILESTONES EXIST.
///
/// Milestones are an EXTENSION, not part of the format: canonical `\u{a7}T`
/// has none, and 48 of 51 fleet specs carry no `| M<n> |` row at all. Against
/// those this fired `in no milestone` on EVERY task -- one violation per row,
/// for declining to use an optional feature. A check that loud is one nobody
/// reads, which is how the real violation hides.
///
/// So the rule is scoped to specs that OPTED IN. A single milestone row is
/// the opt-in signal, and it is the right one: adding the first milestone is
/// the moment "every task belongs to one" starts being a claim the author is
/// making. Below that line the rule has nothing to say, and says it.
#[must_use]
pub fn tasks_in_one_milestone(text: &str) -> Vec<Violation> {
    if !uses_milestones(text) {
        return Vec::new();
    }
    let claimed = claims(text);
    let mut out = duplicate_claims(&claimed);
    for (line, id) in declared_at(text, 'T') {
        if id.suffix.is_empty() && !claimed.contains(&id.num) {
            out.push(unclaimed(&id.label()).at(line));
        }
    }
    out.extend(claims_without_rows(text, &claimed));
    out
}

/// Validate the optional milestone dependency column. Dependencies are
/// `M<n>` ids separated by commas; the legacy four-column shape has none.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn milestone_dependencies_valid(text: &str) -> Vec<Violation> {
    if !has_needs_column(text) {
        return Vec::new();
    }
    let rows: Vec<MilestoneNeed> = text
        .lines()
        .enumerate()
        .filter(|(_, line)| milestone_row(line))
        .map(|(line, raw)| {
            let fields = crate::id::cells(raw);
            MilestoneNeed {
                id: fields.get(1).unwrap_or(&"").trim().to_owned(),
                needs: parse_needs(fields.get(3).copied().unwrap_or("-")),
                line: line.saturating_add(1),
            }
        })
        .collect();
    let known: Vec<&str> = rows.iter().map(|row| row.id.as_str()).collect();
    let mut out = Vec::new();
    for row in &rows {
        for need in &row.needs {
            if !known.contains(&need.as_str()) {
                out.push(
                    Violation::new(
                        "V15",
                        format!("{} needs unknown milestone {need}", row.id),
                    )
                    .why("a dependency must name a declared milestone")
                    .try_(
                        Fix::Judgment,
                        "correct the milestone id or declare it",
                    )
                    .at(row.line),
                );
            }
        }
    }
    for row in &rows {
        if dependency_cycle(&row.id, &rows, &mut Vec::new(), &mut Vec::new()) {
            out.push(Violation::new(
                "V15",
                format!("milestone {} depends on a dependency cycle", row.id),
            )
                .why("milestones must form a DAG so dependency waves can advance")
                .try_(Fix::Judgment, "remove a dependency from the cycle")
                .at(row.line));
        }
    }
    out
}

struct MilestoneNeed {
    id: String,
    needs: Vec<String>,
    line: usize,
}

fn parse_needs(cell: &str) -> Vec<String> {
    cell.split(',')
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "-")
        .map(str::to_owned)
        .collect()
}

#[allow(clippy::too_many_lines)]
fn dependency_cycle(
    id: &str,
    rows: &[MilestoneNeed],
    visiting: &mut Vec<String>,
    done: &mut Vec<String>,
) -> bool {
    if visiting.iter().any(|x| x == id) {
        return true;
    }
    if done.iter().any(|x| x == id) {
        return false;
    }
    let Some(row) = rows.iter().find(|row| row.id == id) else {
        return false;
    };
    visiting.push(id.to_owned());
    let cycle = row
        .needs
        .iter()
        .any(|need| dependency_cycle(need, rows, visiting, done));
    visiting.pop();
    if !cycle {
        done.push(id.to_owned());
    }
    cycle
}

fn unclaimed(label: &str) -> Violation {
    Violation::new("V15", format!("{label} is in no milestone"))
        .why("88 tasks once belonged to none while two gates stayed green")
        .try_(
            Fix::Judgment,
            "add it to the RIGHT milestone's tasks cell; ranges expand",
        )
        .try_(Fix::Judgment, "delete the row, if the work is not real")
}

fn duplicate_claims(claimed: &[u32]) -> Vec<Violation> {
    let mut seen: Vec<u32> = Vec::new();
    let mut out = Vec::new();
    for n in claimed {
        if seen.contains(n) {
            out.push(claimed_twice(*n));
        }
        seen.push(*n);
    }
    out
}

fn claimed_twice(n: u32) -> Violation {
    Violation::new("V15", format!("T{n} is claimed by two milestones"))
        .why("EXACTLY one, or the rule is satisfied by claiming everything")
        .try_(
            Fix::Judgment,
            "decide which milestone owns it, then remove the other claims",
        )
}

/// The other direction: a milestone naming a task that has no row. Without it
/// the rule passes by claiming everything, including work that does not exist.
fn claims_without_rows(text: &str, claimed: &[u32]) -> Vec<Violation> {
    let rows: Vec<u32> = declared(text, 'T').iter().map(|i| i.num).collect();
    claimed
        .iter()
        .filter(|n| !rows.contains(n))
        .map(|n| phantom_claim(*n))
        .collect()
}

fn phantom_claim(n: u32) -> Violation {
    Violation::new("V15", format!("a milestone claims T{n}, which has no row"))
        .why("a renamed or deleted task leaves the claim behind")
        .try_(Fix::Mechanical, "drop the claim")
        .try_(
            Fix::Judgment,
            format!("add the T{n} row, if the work is real"),
        )
}

/// The three statuses FORMAT.md allows, and nothing else.
pub const STATUSES: [&str; 3] = [".", "~", "x"];

/// V25: a task STATUS is `.` todo, `~` wip or `x` done.
///
/// Read from the SECOND pipe field of a `T<n>|` row. A status outside the
/// set renders as ordinary text, so a table full of them looks fine while
/// every runner that reads the column disagrees about the state of the work.
#[must_use]
pub fn statuses_valid(text: &str) -> Vec<Violation> {
    text.lines()
        .enumerate()
        .filter_map(|(i, line)| {
            let id = at_line_start(line).filter(|id| id.kind == 'T')?;
            let status = crate::id::cells(line).get(1).copied()?;
            (!STATUSES.contains(&status)).then(|| {
                bad_status(&id.label(), status).at(i.saturating_add(1))
            })
        })
        .collect()
}

fn bad_status(label: &str, status: &str) -> Violation {
    Violation::new("V25", format!("{label} has status `{status}`"))
        .why("a status outside . ~ x renders fine and every runner reads it differently")
        .try_(
            Fix::Judgment,
            "set it to whichever of `.` todo, `~` wip or `x` done the work \
             actually is",
        )
}

/// Whether this spec uses milestones at all -- V15's opt-in signal.
///
/// A row with an EMPTY tasks cell still counts: the author declared a
/// milestone, so "which tasks are in it" is a fair question.
#[must_use]
pub fn uses_milestones(text: &str) -> bool {
    text.lines().any(milestone_row)
}

/// A `| M<n> |` row: the id cell is `M` and DIGITS, nothing else (B43).
///
/// The prefix alone is not the row. A table whose header names its first
/// column `M` -- `| M | capability | ids | gate to exit |`, measured in a
/// fleet spec -- starts the same way, and read by prefix it became a
/// milestone called `M` claiming nothing. So did any table opening on a
/// word that starts with M (`| Metric |`). One predicate, so the partition,
/// the ship versions and V15's opt-in cannot disagree about which rows count.
fn milestone_row(line: &str) -> bool {
    let fields = crate::id::cells(line);
    line.starts_with("| M")
        && fields
            .get(1)
            .and_then(|id| id.trim().strip_prefix('M'))
            .is_some_and(|n| {
                !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit())
            })
}

/// Every task number claimed by a `| M<n> |` row's THIRD field -- the same
/// cell the original checker reads, so the two cannot disagree about where to
/// look. It is [`milestones`] with the partition flattened away.
#[must_use]
pub fn claims(text: &str) -> Vec<u32> {
    milestones(text).into_iter().flat_map(|(_, t)| t).collect()
}

/// T41: each `| M<n> |` row's id and the task numbers its tasks cell claims,
/// ranges expanded, in FILE order -- the partition V15 checks, handed to a
/// consumer instead of re-read by it (V7).
///
/// A planner filtering by one milestone needs exactly this and nothing
/// `claims` keeps. ENUMERATE, never SELECT (V6): which milestone is next is
/// the caller's call. A suffixed row rides its base (V14), so `T7a` is in
/// whichever milestone claims `7`.
#[must_use]
pub fn milestones(text: &str) -> Vec<(String, Vec<u32>)> {
    let has_needs = has_needs_column(text);
    text.lines()
        .filter(|l| milestone_row(l))
        .map(|l| {
            let fields = crate::id::cells(l);
            let field = |n: usize| fields.get(n).copied().unwrap_or("").trim();
            (
                field(1).to_owned(),
                expand_cell(if has_needs { field(4) } else { field(3) }),
            )
        })
        .collect()
}

/// Milestone ids and their optional dependency ids, in file order.
#[must_use]
#[allow(clippy::too_many_lines)]
pub fn needs(text: &str) -> Vec<(String, Vec<String>)> {
    let has_needs = has_needs_column(text);
    text.lines()
        .filter(|l| milestone_row(l))
        .map(|l| {
            let fields = crate::id::cells(l);
            let field = |n: usize| fields.get(n).copied().unwrap_or("").trim();
            let cell = if has_needs { field(3) } else { "-" };
            (
                field(1).to_owned(),
                cell.split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty() && *s != "-")
                    .map(str::to_owned)
                    .collect(),
            )
        })
        .collect()
}

#[must_use]
pub fn has_needs_column(text: &str) -> bool {
    text.lines().collect::<Vec<_>>().windows(3).any(|window| {
        let [line, separator, row] = window else {
            return false;
        };
        needs_header(line)
            && separator.trim_start().starts_with('|')
            && milestone_row(row)
    })
}

fn needs_header(line: &str) -> bool {
    let fields = crate::id::cells(line);
    ["id", "needs", "tasks"].iter().all(|name| {
        fields
            .iter()
            .any(|field| field.trim().eq_ignore_ascii_case(name))
    })
}

/// V53: each `| M<n> |` row's id and the version its SCOPE cell says it
/// ships as, in FILE order -- the same rows [`milestones`] reads.
///
/// The phrase is `ships as` followed by a backticked version, and the FIRST
/// one wins: a scope recording a move (`` ships as `0.8.0`, MOVED there from
/// `0.7.0` ``) names the old rung too, and only the phrase says which is
/// current. `None` is a milestone that names no version, which a consumer
/// must be able to tell from one nobody read. The version is carried
/// VERBATIM: ordering releases, and choosing which is next, stay the
/// caller's (V6).
#[must_use]
pub fn ships(text: &str) -> Vec<(String, Option<String>)> {
    text.lines()
        .filter(|l| milestone_row(l))
        .map(|l| {
            let fields = crate::id::cells(l);
            let field = |n: usize| fields.get(n).copied().unwrap_or("").trim();
            (field(1).to_owned(), ships_as(field(2)))
        })
        .collect()
}

/// The version after the first `` ships as ` ``, up to its closing backtick.
fn ships_as(scope: &str) -> Option<String> {
    let (_, after) = scope.split_once("ships as `")?;
    let (version, _) = after.split_once('`')?;
    let version = version.trim();
    (!version.is_empty()).then(|| version.to_owned())
}

/// `T1-T4, T12` -> the task numbers it names.
///
/// Ranges are the format's own affordance and the reason the mapping is cheap
/// to maintain: not knowing about them is why the column once got judged a
/// burden and deleted.
#[must_use]
pub fn expand_cell(cell: &str) -> Vec<u32> {
    let mut out = Vec::new();
    for token in cell.split(',') {
        match token.trim().split_once('-') {
            Some((a, b)) => match (task_num(a), task_num(b)) {
                (Some(lo), Some(hi)) => out.extend(lo..=hi),
                _ => continue,
            },
            None => out.extend(task_num(token)),
        }
    }
    out
}

fn task_num(s: &str) -> Option<u32> {
    s.trim().strip_prefix('T')?.parse().ok()
}

/// One named record: the id that owns it, and a marker substring of it.
pub type Record = (String, String);

/// V16: considered-and-CLOSED records SURVIVE -- rejected, or DEFERRED
/// under a stated trigger.
///
/// An option recorded with its rejection & the trigger that would reopen it
/// is what makes a decision AUDITABLE rather than merely obeyable, and
/// compaction must never trade one away for bytes.
///
/// `expected` is the CALLER's, and that is the whole design: survival is a
/// claim about edits over time, so no single text can say what used to be in
/// it. The checker owns the rule; the repo being checked owns the list.
///
/// Checked by NAMED records rather than a word count, because an arbitrary
/// threshold on how often a word appears either fires on nothing or fires on
/// prose edits that changed no decision.
#[must_use]
pub fn records_survive(text: &str, expected: &[Record]) -> Vec<Violation> {
    expected
        .iter()
        .filter(|(id, marker)| !body(text, id).contains(marker.as_str()))
        .map(|(id, marker)| lost_record(id, marker, line_of(text, id)))
        .collect()
}

/// V16 offers NO mechanical direction, and that is the point rather than an
/// omission. Restoring a deleted record needs the record; deciding the option
/// no longer needs one changes intent. Both are judgement, so an agent that
/// hits this must stop, which is exactly what compaction trading a record
/// away for bytes should feel like.
fn lost_record(id: &str, marker: &str, line: usize) -> Violation {
    Violation::new("V16", format!("{id} lost its `{marker}` record"))
        .why("a closed option without its record is obeyable but not auditable")
        .try_(
            Fix::Judgment,
            "restore the record, or record why the option no longer needs one",
        )
        .at(line)
}

/// The 1-based line a declaration sits on, or 0 if it is gone entirely.
fn line_of(text: &str, id: &str) -> usize {
    text.lines()
        .enumerate()
        .find(|(_, l)| at_line_start(l).is_some_and(|i| i.label() == id))
        .map_or(0, |(i, _)| i.saturating_add(1))
}

/// The body of one declaration, up to the next one.
///
/// Scoped rather than searching the whole file: a marker that moved to some
/// other rule would otherwise still count as present, and "the record is
/// somewhere" is not the claim V16 makes.
#[must_use]
pub fn body(text: &str, id: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in text.lines() {
        match at_line_start(line) {
            Some(found) if found.label() == id => inside = true,
            Some(_) => inside = false,
            None => {}
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    out
}

/// Parse a `.spec-records` baseline: `<id>` then whitespace then the marker,
/// which runs to end of line so it may contain spaces. `#` comments and blank
/// lines are skipped.
#[must_use]
pub fn parse_records(text: &str) -> Vec<Record> {
    text.lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .filter_map(|l| l.split_once(char::is_whitespace))
        .map(|(id, marker)| (id.to_owned(), marker.trim().to_owned()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A minimal spec with every section, in order, that all five rules
    /// accept. The companion to every planted violation below: a guard that
    /// rejected everything would pass an all-planted suite (V18).
    const REAL: [&str; 27] = [
        "# spec",
        "",
        "## \u{a7}G GOAL",
        "one line.",
        "",
        "## \u{a7}C CONSTRAINTS",
        "- a bullet",
        "",
        "## \u{a7}I INTERFACES",
        "- `cmd foo` -- does a thing",
        "",
        "## \u{a7}V INVARIANTS",
        "V1: **a rule.** cited by T1.",
        "V3: **a gap above is fine.** V1 is cited here too.",
        "",
        "## \u{a7}T TASKS",
        "| id | scope | tasks | done-when |",
        "|----|-------|-------|-----------|",
        "| M1 | first | T1-T2, T4 | done |",
        "T1|x|a task|V1",
        "T2|.|another|V3",
        "T2a|.|rides its base|V1",
        "T4|.|after a gap|V1",
        "",
        "## \u{a7}B BUGS",
        "id|date|cause|fix",
        "B1|2026-08-01|a cause|a fix",
    ];

    fn real() -> String {
        REAL.join("\n")
    }

    /// Swap two whole lines. A `replace` pair cannot do this: the second call
    /// finds the header the first one just wrote and undoes it -- which is
    /// exactly how the first version of this test passed while planting
    /// nothing at all.
    fn swap_lines(text: &str, a: &str, b: &str) -> String {
        text.lines()
            .map(|l| match l {
                _ if l == a => b,
                _ if l == b => a,
                _ => l,
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn all(text: &str) -> Vec<Violation> {
        let mut out = sections_ordered(text);
        out.extend(ids_unique(text));
        out.extend(citations_resolve(text));
        out.extend(rows_sorted(text));
        out.extend(tasks_in_one_milestone(text));
        out
    }

    /// The companion for all five rules at once: every real shape passes.
    #[test]
    fn a_well_formed_spec_has_no_violations() {
        assert_eq!(all(&real()), Vec::<Violation>::new());
    }

    fn v11_says(text: &str, want: &str) {
        let got = sections_ordered(text);
        assert!(
            got.iter().any(|v| v.msg.contains(want)),
            "want {want}: {got:?}"
        );
    }

    /// A header lost to an edit. Everything under it is still there and still
    /// reads fine, which is the problem: it is no longer in any section.
    ///
    /// This is what survived the calibration. The rule no longer asks whether
    /// the header is PRESENT -- it asks whether anything was left stranded by
    /// its absence, which is the same defect and nothing more.
    #[test]
    fn v11_rejects_items_whose_header_is_gone() {
        v11_says(&real().replace("## \u{a7}B BUGS", "## BUGS"), "no `##");
    }

    /// The companion, and the whole point of T15: a spec that simply HAS no
    /// bugs yet needs no §B, and 4.1.0 says so. The old rule failed 49 of 51
    /// fleet specs largely on this.
    #[test]
    fn v11_accepts_a_section_that_is_absent_with_nothing_under_it() {
        let text = real();
        let cut = text.split("## \u{a7}B BUGS").next().unwrap_or_default();
        assert_eq!(sections_ordered(cut), Vec::<Violation>::new());
    }

    /// V11 is LABEL-AGNOSTIC: the section exists, whatever it is called.
    /// Only 16 of 51 fleet specs spell these headers exactly as `SECTIONS`
    /// does, and calling the other 35 "missing" was a true rule delivering a
    /// false message. Whether the label carries the canonical word is T17's.
    #[test]
    fn v11_finds_a_section_under_any_label() {
        for label in ["", " Invariants", " \u{2014} Invariants", " INVARIANTS"]
        {
            let text = real().replace(
                "## \u{a7}V INVARIANTS",
                &format!("## \u{a7}V{label}"),
            );
            assert_eq!(
                sections_ordered(&text),
                Vec::<Violation>::new(),
                "label {label:?}"
            );
        }
    }

    /// ...but a HEADING that merely starts with a section letter is not that
    /// section. `## §T55-PLAN` is a real fleet heading, and reading it as §T
    /// would silently satisfy the rule with a document that has no §T at all.
    #[test]
    fn a_heading_that_runs_into_the_letter_is_not_a_section() {
        let text = real().replace("## \u{a7}T TASKS", "## \u{a7}T55-PLAN");
        v11_says(&text, "no `##");
    }

    /// V27, planted with the case that motivated it: six fleet repos use the
    /// canonical letters for other concepts. `§V VERSIONING` holds version
    /// pinning, so `§V.2` means something different there than everywhere
    /// else -- and FORMAT.md's ADDRESSING promises zero ambiguity.
    ///
    /// JUDGMENT, not mechanical: the content has to move to another section,
    /// and no header rewrite can do that. An agent applying this unattended
    /// would file version pinning under INVARIANTS and call it canonical.
    #[test]
    fn v27_rejects_a_letter_used_for_another_concept() {
        for (canonical, wrong) in [
            ("## \u{a7}V INVARIANTS", "## \u{a7}V VERSIONING"),
            ("## \u{a7}T TASKS", "## \u{a7}T TESTING"),
            ("## \u{a7}B BUGS", "## \u{a7}B BUILD"),
        ] {
            let got = labels_canonical(&real().replace(canonical, wrong));
            assert_eq!(got.len(), 1, "{wrong}: {got:?}");
            assert!(
                got.first().is_some_and(|v| !v.is_mechanical()),
                "{wrong} must be judgement -- the content moves: {got:?}"
            );
        }
    }

    /// A SYNONYM is still a violation, but a repairable one: the section
    /// holds what the letter promises, so writing the canonical word and
    /// keeping the old label as a note is lossless and computable.
    #[test]
    fn v27_calls_a_listed_synonym_mechanical() {
        let text =
            real().replace("## \u{a7}I INTERFACES", "## \u{a7}I SURFACES");
        let got = labels_canonical(&text);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got.first().is_some_and(Violation::is_mechanical), "{got:?}");
    }

    /// A BARE header names nothing at all, so appending the canonical word is
    /// the single correct edit -- mechanical for the same reason.
    #[test]
    fn v27_calls_a_bare_header_mechanical() {
        let text = real().replace("## \u{a7}V INVARIANTS", "## \u{a7}V");
        let got = labels_canonical(&text);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got.first().is_some_and(Violation::is_mechanical), "{got:?}");
    }

    /// The companion, and the reason this rule is worth having: 236 of 261
    /// fleet headers ALREADY carry the word. A qualifier, a dash, a case
    /// change and a parenthetical all pass, so the rule cannot satisfy itself
    /// by rejecting every header that is not byte-identical to SECTIONS.
    #[test]
    fn v27_accepts_every_header_that_names_the_concept() {
        for label in [
            "## \u{a7}B BUGS",
            "## \u{a7}B Bugs",
            "## \u{a7}B \u{2014} Bugs / Known Issues",
            "## \u{a7}B bug log",
        ] {
            let text = real().replace("## \u{a7}B BUGS", label);
            assert_eq!(
                labels_canonical(&text),
                Vec::<Violation>::new(),
                "{label}"
            );
        }
    }

    /// An UNKNOWN letter has no canonical word, so it is not this rule's
    /// business -- same tolerance V11 grants it.
    #[test]
    fn v27_ignores_an_extension_section() {
        let text = format!("{}\n## \u{a7}E DECISIONS\nprose.\n", real());
        assert_eq!(labels_canonical(&text), Vec::<Violation>::new());
    }

    /// One misplaced section is ONE violation, and it names the section that
    /// actually moved.
    ///
    /// A fleet spec carries §R after §B. Walking in canonical order and
    /// comparing positions reported that as THREE violations -- against §V,
    /// §T and §B, none of which had moved -- because one late section makes
    /// every section before it look early. `migrate` reads this to decide
    /// what to move, so blaming the wrong three would move the wrong three.
    #[test]
    fn a_late_section_is_blamed_alone() {
        let text = real().replace(
            "## \u{a7}I INTERFACES",
            "## \u{a7}I INTERFACES\nplaceholder\n",
        );
        let moved = format!("{text}\n## \u{a7}R RESEARCH\nR1|a|b|c\n");
        let got = sections_ordered(&moved);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got.first().is_some_and(|v| v.msg.contains("\u{a7}R")),
            "must name the section that moved: {got:?}"
        );
    }

    /// 4.1.0's `§R`, accepted: a research row is an ordinary pipe row, so
    /// nothing here needed a rule of its own.
    #[test]
    fn v11_accepts_a_research_section() {
        let with_r = real().replace(
            "## \u{a7}V INVARIANTS",
            "## \u{a7}R RESEARCH\nid|topic|finding|src\nR1|jwt|`jose` wins|url\n\n## \u{a7}V INVARIANTS",
        );
        assert_eq!(sections_ordered(&with_r), Vec::<Violation>::new());
    }

    /// ...and an R row with no §R above it is stranded, exactly as a T or B
    /// row would be. This is the half that proves acceptance is not blindness.
    #[test]
    fn v11_rejects_a_research_row_with_no_section() {
        let orphan = real().replace(
            "## \u{a7}V INVARIANTS",
            "R1|jwt|`jose` wins|url\n\n## \u{a7}V INVARIANTS",
        );
        v11_says(&orphan, "no `##");
    }

    /// §R is OPTIONAL -- present only if `/research` ran -- so its absence
    /// must stay silent. `real()` has none, and this pins that.
    #[test]
    fn a_spec_with_no_research_section_still_passes() {
        assert!(!real().contains("\u{a7}R"), "the fixture must have no §R");
        assert_eq!(sections_ordered(&real()), Vec::<Violation>::new());
    }

    /// V12 and V14 cover §R for free, which was the whole argument for
    /// teaching the grammar one letter instead of writing new rules.
    #[test]
    fn v12_and_v14_reach_research_rows_for_free() {
        let dup = "## \u{a7}R RESEARCH\nR1|a|b|c\nR1|d|e|f\n";
        assert!(ids_unique(dup).iter().any(|v| v.rule == "V12"), "V12");
        let unsorted = "## \u{a7}R RESEARCH\nR2|a|b|c\nR1|d|e|f\n";
        assert!(rows_sorted(unsorted).iter().any(|v| v.rule == "V14"), "V14");
    }

    /// Extension sections are real and in fleet use -- §E, §O, §P, §X.
    /// Only the KNOWN letters are ordered against each other; an unknown one
    /// between them is not the checker's business.
    #[test]
    fn v11_tolerates_an_unknown_section_letter() {
        let with_ext = real().replace(
            "## \u{a7}T TASKS",
            "## \u{a7}E DECISIONS\n\nsome prose.\n\n## \u{a7}T TASKS",
        );
        assert_eq!(sections_ordered(&with_ext), Vec::<Violation>::new());
    }

    /// V39, the shape it is FOR: a spec that spans a directory tree declares
    /// its edges in `§F` and its derived navigation in `§N`, and both sit
    /// between `§G` and `§C` -- the edges are structure, so a reader meets
    /// them before the constraints written in their terms.
    fn federating(text: &str) -> String {
        text.replace(
            "## \u{a7}C CONSTRAINTS",
            "## \u{a7}F FEDERATION\n- `../SPEC.md` is the parent\n\n\
             ## \u{a7}N NAV\n- up: `../SPEC.md`\n\n## \u{a7}C CONSTRAINTS",
        )
    }

    #[test]
    fn v39_accepts_the_federating_pair_in_rank() {
        let text = federating(&real());
        assert_eq!(sections_ordered(&text), Vec::<Violation>::new());
        assert_eq!(labels_canonical(&text), Vec::<Violation>::new());
    }

    /// PLANTED (V18): rank is the half a constant change can get wrong
    /// silently, so each new letter is placed after `§C` and must be blamed
    /// BY NAME -- the `§R`-after-`§B` defect one letter further out.
    #[test]
    fn v39_rejects_a_federating_section_out_of_rank() {
        for (header, body) in [
            ("## \u{a7}F FEDERATION", "- `../SPEC.md` is the parent"),
            ("## \u{a7}N NAV", "- up: `../SPEC.md`"),
        ] {
            let late = real().replace(
                "## \u{a7}I INTERFACES",
                &format!("{header}\n{body}\n\n## \u{a7}I INTERFACES"),
            );
            let got = sections_ordered(&late);
            assert_eq!(got.len(), 1, "{header}: {got:?}");
            assert!(
                got.first().is_some_and(|v| v.msg.contains(header)),
                "{header}: {got:?}"
            );
        }
    }

    /// A minimal spec carrying one federating header, in rank.
    fn one_header(label: &str) -> String {
        format!(
            "## \u{a7}G GOAL\none line.\n\n{label}\n- an edge\n\n\
             ## \u{a7}C CONSTRAINTS\n- a bullet\n"
        )
    }

    /// V27 matches a STEM, so every spelling a real header wears passes.
    /// `Navigation` is why the word is `nav` rather than `navigation`.
    #[test]
    fn v39_accepts_every_spelling_of_the_new_headers() {
        for label in [
            "## \u{a7}F FEDERATION",
            "## \u{a7}F Federation",
            "## \u{a7}F \u{2014} Federation",
            "## \u{a7}N NAV",
            "## \u{a7}N Nav",
            "## \u{a7}N \u{2014} Navigation",
        ] {
            let text = one_header(label);
            let got = [labels_canonical(&text), sections_ordered(&text)];
            assert_eq!(got.concat(), Vec::<Violation>::new(), "{label}");
        }
    }

    /// The ambiguity V39 exists to end: the letter spent on another concept.
    /// It was LEGAL the day before -- V11 passes an unknown letter untouched
    /// and V27 had no word to hold it to -- which is exactly why claiming the
    /// letter after a second reader picked `§F FIXTURES` would have cost a
    /// collision no header rewrite repairs.
    #[test]
    fn v39_rejects_a_new_letter_used_for_another_concept() {
        for wrong in ["## \u{a7}F FIXTURES", "## \u{a7}N NOTES"] {
            let text = format!("{}\n{wrong}\n- prose.\n", real());
            let got = labels_canonical(&text);
            assert_eq!(got.len(), 1, "{wrong}: {got:?}");
            assert!(
                got.first().is_some_and(|v| !v.is_mechanical()),
                "{wrong} must be judgement -- the content moves: {got:?}"
            );
        }
    }

    /// THE COMPANION, and the one that matters most here: a spec carrying
    /// NEITHER section is untouched. Absence is legal (V11), and this rule's
    /// failure mode is LOUDNESS on every repo that declined an optional
    /// feature -- V15's own history, fired on all 48 specs with no milestone
    /// row.
    #[test]
    fn a_spec_carrying_neither_new_section_is_untouched() {
        let text = real();
        assert!(!text.contains("\u{a7}F"), "the fixture must carry no §F");
        assert!(!text.contains("\u{a7}N"), "the fixture must carry no §N");
        assert_eq!(all(&text), Vec::<Violation>::new());
        assert_eq!(labels_canonical(&text), Vec::<Violation>::new());
    }

    /// A spec whose V3 is retired by V1, in the canonical mark.
    fn retiring(tag: &str) -> String {
        real().replace("V3: **a gap above is fine.**", &format!("V3: {tag}"))
    }

    /// V41's companion FIRST: a well-formed mark is SILENT, and a spec that
    /// carries none is untouched. This rule's failure mode is noise on a
    /// legal file, and the fleet writes retirement in prose today -- zero
    /// specs use the bracket form, so a rule that fired on the prose would
    /// be loud on every repo that never opted in.
    #[test]
    fn v41_is_silent_on_a_well_formed_mark_and_on_none() {
        let live = retiring("**retired.** V1 replaced it [superseded by V1]");
        assert_eq!(supersessions_resolve(&live), Vec::<Violation>::new());
        assert_eq!(supersessions_resolve(&real()), Vec::<Violation>::new());
        let prose = retiring("**retired.** superseded by V1, in prose");
        assert_eq!(supersessions_resolve(&prose), Vec::<Violation>::new());
    }

    /// B30, and the shape the test above MISSED: prose that mentions the
    /// words AND carries a bracket later on.
    ///
    /// `V6 was superseded by V7 [B14].` parsed as a mark naming V7, so V41
    /// reported V7 as superseded by ITSELF. The companion above used prose
    /// with no `]` -- the one prose shape that was already safe -- so it
    /// asserted the property while testing the case that could not fail.
    /// The bracket is part of the marker, not punctuation near it.
    #[test]
    fn v41_ignores_the_words_without_an_opening_bracket() {
        for prose in [
            "**a rule.** V1 was superseded by V3 [B14].",
            "**a rule.** see the note on superseded by V1 (below] here",
        ] {
            let text = retiring(prose);
            assert_eq!(
                supersessions_resolve(&text),
                Vec::<Violation>::new(),
                "{prose}"
            );
        }
    }

    /// PLANTED: a rule that retires ITSELF. V13 cannot see this -- the
    /// citation resolves perfectly well -- which is the whole reason this
    /// rule is not folded into it.
    #[test]
    fn v41_rejects_a_rule_that_supersedes_itself() {
        let text = retiring("**retired by nothing.** [superseded by V3]");
        let got = supersessions_resolve(&text);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got.first().is_some_and(|v| v.msg.contains("itself")),
            "{got:?}"
        );
    }

    /// PLANTED: the mark points at a rule that is ITSELF retired, so a
    /// reader following it lands on law that is also dead. Mechanical to
    /// repair -- retag to whatever superseded the winner -- and mechanical
    /// is what the fix says, because nothing here needs a judgement.
    #[test]
    fn v41_rejects_a_mark_that_points_at_dead_law() {
        let text = real()
            .replace(
                "V1: **a rule.** cited by T1.",
                "V1: **also retired.** [superseded by V3]",
            )
            .replace(
                "V3: **a gap above is fine.** V1 is cited here too.",
                "V3: **retired.** [superseded by V1]",
            );
        let got = supersessions_resolve(&text);
        assert!(got.iter().any(|v| v.msg.contains("retired too")), "{got:?}");
        assert!(got.iter().all(Violation::is_mechanical), "{got:?}");
    }

    /// MANY winners, because a rule that is SPLIT is replaced by several --
    /// measured in the fleet as `superseded by V17, V18`. Each is checked,
    /// so a good winner beside a bad one does not launder it.
    #[test]
    fn v41_reads_every_winner_a_mark_names() {
        let text = retiring("**split.** [superseded by V1, V3]");
        let got = supersessions_resolve(&text);
        assert_eq!(got.len(), 1, "the self-reference alone: {got:?}");
        assert!(
            got.first().is_some_and(|v| v.msg.contains("itself")),
            "{got:?}"
        );
    }

    /// A marker inside BACKTICKS is a literal, reusing V13's own boundary
    /// (V7) -- this document shows the mark as an example, and an example is
    /// not a mark.
    #[test]
    fn v41_ignores_a_mark_shown_as_an_example() {
        let text = retiring("**a rule about marks.** `[superseded by V3]`");
        assert_eq!(supersessions_resolve(&text), Vec::<Violation>::new());
    }

    /// The mark is read on `\u{a7}V` DECLARATIONS only. A task row saying a
    /// task was superseded is ordinary prose, and the fleet writes exactly
    /// that today -- `T22|x|dead: cycle guard superseded by ...`.
    #[test]
    fn v41_says_nothing_about_a_task_row() {
        let text = real()
            .replace("T2|.|another|V3", "T2|.|dead [superseded by T2]|V3");
        assert_eq!(supersessions_resolve(&text), Vec::<Violation>::new());
    }

    /// V42, PLANTED: a literal pipe in the text moves the field boundary,
    /// so the last field stops being citations. The row still LOOKS fine,
    /// PLANTED (V49): a §T written as a markdown table is COUNTED.
    ///
    /// The shape B15 measured -- 21 fleet specs, 1,227 rows, 16 of them
    /// passing `check` with their whole task section invisible. One finding
    /// for the section, naming how many and the one action that fixes it.
    #[test]
    fn a_section_written_in_a_dialect_is_reported_once_with_its_count() {
        let text = "## \u{a7}T TASKS\n\
            | id | status | task | cites |\n\
            | --- | --- | --- | --- |\n\
            | T1 | x | first | - |\n\
            | T2 | . | second | - |\n";
        let found = rows_are_readable(text);
        assert_eq!(found.len(), 1, "one per SECTION, not per row: {found:?}");
        let one = found.first().map(ToString::to_string).unwrap_or_default();
        assert!(one.contains("V49"), "{one}");
        assert!(one.contains("2 declarations"), "{one}");
        assert!(one.contains("\u{a7}T"), "{one}");
    }

    /// The count is what `tasks` reports too, from the SAME reading (V7).
    #[test]
    fn the_count_is_per_section_and_survives_a_mixed_section() {
        let text =
            "## \u{a7}T TASKS\n\nT1|x|read fine|-\n| T2 | . | not | - |\n";
        let got = unread_rows(text);
        assert_eq!(got.len(), 1);
        assert_eq!(got.first().map(|u| (u.kind, u.count)), Some(('T', 1)));
    }

    /// An ordinal §V list is the same defect in another dialect, so it
    /// arrives free -- and proves the rule reads `migrate` rather than
    /// hard-coding what a table looks like.
    #[test]
    fn an_ordinal_invariant_list_is_counted_too() {
        let text =
            "## \u{a7}V INVARIANTS\n\n1. the first rule.\n2. the second.\n";
        assert_eq!(
            unread_rows(text).first().map(|u| (u.kind, u.count)),
            Some(('V', 2))
        );
    }

    /// The COMPANION (V18): every shape the format PERMITS stays silent.
    ///
    /// A guard that counted every table would fire on the milestone rows in
    /// `real()` -- which is the construct FORMAT.md renders AS a table -- and
    /// on a fenced example, which is somebody's illustration (B14).
    #[test]
    fn a_canonical_spec_has_nothing_unread() {
        assert_eq!(rows_are_readable(&real()), Vec::<Violation>::new());
        let fenced = "## \u{a7}T TASKS\n\n```\n| T1 | x | shown | - |\n```\n";
        assert_eq!(unread_rows(fenced), Vec::<Unread>::new());
        let milestone =
            "## \u{a7}T TASKS\n\n| M1 | scope | T1 | done |\nT1|x|a|-\n";
        assert_eq!(unread_rows(milestone), Vec::<Unread>::new());
    }

    /// which is why nothing caught it for eight rows of our own spec.
    #[test]
    fn v42_rejects_a_row_whose_literal_pipe_is_unescaped() {
        let text = real()
            .replace("T1|x|a task|V1", "T1|x|a task showing a `| M1 |` row|V1");
        let got = rows_escape_pipes(&text);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got.first().is_some_and(|v| v.msg.contains("not 4")),
            "{got:?}"
        );
        assert!(got.first().is_some_and(Violation::is_mechanical), "{got:?}");
    }

    /// ...and ESCAPED, the same row is fine. This is the companion that
    /// keeps the rule about the ESCAPE rather than about the character:
    /// FORMAT.md permits a literal pipe, it requires it be written `\|`.
    #[test]
    fn v42_accepts_the_same_pipe_once_it_is_escaped() {
        let text = real()
            .replace("T1|x|a task|V1", "T1|x|a task showing a \\| row|V1");
        assert_eq!(rows_escape_pipes(&text), Vec::<Violation>::new());
    }

    /// The OTHER direction, which went unreported until a review asked for
    /// it: a row missing its last field emits an empty `cites`, which reads
    /// exactly like a row that cites nothing. That is B29's
    /// indistinguishability from the near side.
    #[test]
    fn v42_rejects_a_row_with_too_few_fields() {
        let text =
            real().replace("T1|x|a task|V1", "T1|x|a task with no cites");
        let got = rows_escape_pipes(&text);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(
            got.first()
                .is_some_and(|v| v.msg.contains("3 fields, not 4")),
            "{got:?}"
        );
        assert!(
            got.first().is_some_and(|v| !v.is_mechanical()),
            "adding a missing field is judgement: {got:?}"
        );
    }

    /// The companion that matters most: a well-formed spec is SILENT, and a
    /// row is judged only when it IS a row. A `\u{a7}V` statement carries no
    /// fields, and the milestone table's own rows open with a pipe rather
    /// than an id, so neither is this rule's business.
    #[test]
    fn v42_is_silent_on_rows_that_are_well_formed() {
        assert_eq!(rows_escape_pipes(&real()), Vec::<Violation>::new());
        let statement = "## \u{a7}V INVARIANTS\nV1: **a | b | c.**\n";
        assert_eq!(rows_escape_pipes(statement), Vec::<Violation>::new());
    }

    /// Order is part of the format, not a convention, because every `§S.n`
    /// address is read against it.
    #[test]
    fn v11_rejects_a_misordered_section() {
        let swapped =
            swap_lines(&real(), "## \u{a7}V INVARIANTS", "## \u{a7}T TASKS");
        v11_says(&swapped, "out of order");
    }

    /// V12, planted: the same id declared twice. And the companion that
    /// matters most here -- a GAP is not a violation, or every spec that ever
    /// retired a number would be red.
    #[test]
    fn v12_rejects_a_repeat_but_allows_a_gap() {
        let dup = real().replace("V3: **a gap", "V1: **a gap");
        assert!(
            ids_unique(&dup).iter().any(|v| v.msg.contains("`V1`")),
            "{:?}",
            ids_unique(&dup)
        );
        // real() declares V1 and V3 -- V2 is a gap, and it is clean.
        assert!(ids_unique(&real()).is_empty());
    }

    /// V13, planted: a citation to an invariant that was never declared.
    #[test]
    fn v13_rejects_a_dangling_citation() {
        let dangling = real().replace("T1|x|a task|V1", "T1|x|a task|V99");
        assert!(
            citations_resolve(&dangling)
                .iter()
                .any(|v| v.msg.contains("V99")),
            "{:?}",
            citations_resolve(&dangling)
        );
    }

    const CITES: &str = "## \u{a7}C CONSTRAINTS\n- C1: c\n- C8b: d\n\n\
        ## \u{a7}I INTERFACES\n- cmd: `x`\n\n\
        ## \u{a7}V INVARIANTS\nV1: v\n\n## \u{a7}T TASKS\n\
        id|status|task|cites\n";

    /// V13, planted: `C`, `T` and `I.` cites that name nothing.
    #[test]
    fn v13_rejects_dangling_c_t_and_i_cites() {
        let text = format!("{CITES}T1|.|t|V1,C99,I.nope,T7\n");
        let got = citations_resolve(&text);
        for want in ["C99", "I.nope", "T7"] {
            assert!(
                got.iter().any(|v| v.msg.contains(want)),
                "{want}: {got:?}"
            );
        }
        assert_eq!(got.len(), 3, "{got:?}");
    }

    /// V13's companion: every real shape resolves, suffixed ids included.
    #[test]
    fn v13_accepts_real_c_t_and_i_cites() {
        let text = format!(
            "{CITES}V2a: a suffixed invariant.\nT1|.|t|V1,V2a,C1,C8b,I.cmd\nT2|.|t|T1,`C99`\n"
        );
        assert_eq!(citations_resolve(&text), Vec::<Violation>::new());
    }

    /// Everything a finding OFFERS, joined -- the message plus its ranked
    /// directions, which is where a repair lives.
    fn advice(found: &[Violation]) -> String {
        found
            .iter()
            .flat_map(|v| {
                std::iter::once(v.msg.clone())
                    .chain(v.directions.iter().map(|d| d.action.clone()))
            })
            .collect::<Vec<String>>()
            .join(" | ")
    }

    /// B26: on a line that names ANOTHER spec, V13 says the right thing and
    /// then offers two fixes that are both wrong -- point it elsewhere, or
    /// declare a rule that exists in the other file. `\u{a7}F` made that line
    /// an ordinary thing to write, so the branch that added the section owes
    /// the message.
    #[test]
    fn v13_names_the_cross_file_repair_when_the_line_names_a_spec() {
        let text = "## \u{a7}F FEDERATION\n\
                    - down: worker/SPEC.md V2 -- the rule it refines.\n";
        let got = citations_resolve(text);
        let first = advice(&got);
        assert!(first.contains("backticks"), "{first}");
        assert!(first.contains("V19"), "{first}");
    }

    /// PLANTED (V50): in a FEDERATED node the edge is declared once and the
    /// citation is plain prose, so B26's line-level test never fires.
    ///
    /// The reported case (B40): a child's rule cited from its parent, and
    /// both judgments pointing the wrong way -- it already named the rule
    /// meant, and declaring it would duplicate an id another node owns.
    #[test]
    fn v13_names_the_nodes_when_the_spec_declares_a_federation() {
        let text = "## \u{a7}F FEDERATION\n\
                    dir|owns|\u{22a5}owns|tokens\n\
                    api|the http surface|the schema|-\n\
                    db|the schema|the http surface|-\n\n\
                    ## \u{a7}V INVARIANTS\n\
                    V13: **a rule.** it leans on V10.\n";
        let first = advice(&citations_resolve(text));
        assert!(first.contains("federates with api, db"), "{first}");
        assert!(first.contains("`api:V10`"), "names the form: {first}");
        assert!(first.contains("V19"), "{first}");
    }

    /// ...and the form it names RESOLVES, which is the half a message can
    /// get wrong while reading perfectly: advice nobody checked against the
    /// rule it is advice about.
    #[test]
    fn the_form_v13_recommends_actually_passes() {
        let text = "## \u{a7}F FEDERATION\n\
                    dir|owns|\u{22a5}owns|tokens\n\
                    api|the http surface|the schema|-\n\n\
                    ## \u{a7}V INVARIANTS\n\
                    V13: **a rule.** it leans on `api:V10`.\n";
        assert_eq!(citations_resolve(text), Vec::<Violation>::new());
    }

    /// The nodes are read from BOTH halves of the federation: `\u{a7}F` names
    /// the children a directory owns, `\u{a7}N` the neighbours it reaches,
    /// and a leaf declares no edges while still having neighbours.
    #[test]
    fn the_nodes_come_from_the_edges_and_the_nav_alike() {
        let f =
            "## \u{a7}F FEDERATION\ndir|owns|\u{22a5}owns|tokens\napi|a|b|-\n";
        assert_eq!(federated_with(f), vec!["api".to_owned()]);
        let n = "## \u{a7}N NAV\nrel|path|lens\nup|-|-\nself|.|-\nsib|tests|the fixtures\n";
        assert_eq!(federated_with(n), vec!["tests".to_owned()]);
    }

    /// The COMPANION (V18): a spec that declares NO edges is told nothing
    /// about nodes. Advice offered everywhere is advice nobody reads, which
    /// is the failure V15 recorded and this rule is one finding away from.
    #[test]
    fn a_spec_with_no_federation_is_told_nothing_about_nodes() {
        let text = "## \u{a7}V INVARIANTS\nV1: **a rule.** see V9\n";
        let first = advice(&citations_resolve(text));
        assert!(!first.contains("federates"), "{first}");
        assert_eq!(federated_with(text), Vec::<String>::new());
        assert_eq!(federated_with(&real()), Vec::<String>::new());
    }

    /// The companion, and the one that keeps the advice from becoming noise:
    /// an ORDINARY dangling citation is told none of that. A rule that
    /// offered every repair on every finding would be a rule nobody reads to
    /// the end of.
    #[test]
    fn an_ordinary_dangling_citation_gets_no_cross_file_advice() {
        let text = "## \u{a7}V INVARIANTS\nV1: **a rule.** see V9\n";
        let got = citations_resolve(text);
        let first = advice(&got);
        assert!(!first.contains("backticks"), "{first}");
        assert!(first.contains("V9"), "{first}");
    }

    /// ...and the file name is read OUTSIDE backticks, like everything else
    /// V13 reads (V7). A spec DISCUSSING `worker/SPEC.md` in a code span is
    /// not naming a neighbour.
    #[test]
    fn a_spec_file_inside_backticks_does_not_trigger_the_advice() {
        let text = "## \u{a7}V INVARIANTS\n\
                    V1: **paths like `worker/SPEC.md` are literals.** see V9\n";
        let got = citations_resolve(text);
        let first = advice(&got);
        assert!(!first.contains("backticks"), "{first}");
    }

    /// V14, planted: two rows swapped. The companion is in `real()`, where
    /// `T2a` follows `T2` and precedes `T4` -- the case lexical ordering gets
    /// wrong, since "T2a" sorts before "T4" only by luck of the alphabet.
    #[test]
    fn v14_rejects_an_out_of_order_row() {
        let swapped = real().replace(
            "T1|x|a task|V1\nT2|.|another|V3",
            "T2|.|another|V3\nT1|x|a task|V1",
        );
        assert!(!rows_sorted(&swapped).is_empty());
        assert!(rows_sorted(&real()).is_empty());
    }

    /// V15 fails in three directions, so it is planted three times below. A
    /// guard that caught only the first would look just as green as one that
    /// caught all three -- and the first is the one that already happened.
    fn v15_says(text: &str, want: &str) {
        let got = tasks_in_one_milestone(text);
        assert!(
            got.iter().any(|v| v.msg.contains(want)),
            "want {want}: {got:?}"
        );
    }

    /// The measured failure: 88 tasks belonged to no milestone.
    #[test]
    fn v15_rejects_a_task_in_no_milestone() {
        let orphan = real().replace("| T1-T2, T4 |", "| T1-T2 |");
        v15_says(&orphan, "T4 is in no milestone");
    }

    /// The companion T15 added: a spec with NO milestone rows has not opted
    /// in, so the rule says nothing. It used to say `in no milestone` once
    /// per task -- 48 of 51 fleet specs, every row, for declining an optional
    /// feature. The planted case above proves it still fires where the author
    /// DID opt in, so this cannot be a check that was simply switched off.
    #[test]
    fn v15_is_silent_where_no_milestone_row_exists() {
        let none: String = real()
            .lines()
            .filter(|l| !l.starts_with("| M"))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(!uses_milestones(&none), "the fixture still has a row");
        assert_eq!(tasks_in_one_milestone(&none), Vec::<Violation>::new());
    }

    /// EXACTLY one, so two claims on one task is a violation too -- otherwise
    /// the rule is satisfied by claiming everything everywhere.
    #[test]
    fn v15_rejects_a_task_claimed_twice() {
        let twice = real().replace(
            "| M1 | first | T1-T2, T4 | done |",
            "| M1 | first | T1-T2, T4 | done |\n| M2 | second | T1 | done |",
        );
        v15_says(&twice, "claimed by two");
    }

    /// And the mirror: a milestone naming work that has no row, which is what
    /// a renamed or deleted task leaves behind.
    #[test]
    fn v15_rejects_a_milestone_claiming_a_missing_row() {
        let phantom = real().replace("| T1-T2, T4 |", "| T1-T2, T4, T9 |");
        v15_says(&phantom, "has no row");
    }

    /// Ranges are the affordance that makes the milestone column cheap, so
    /// they get their own test: `T1-T2, T4` is three tasks, not two tokens.
    #[test]
    fn a_range_expands_and_a_suffixed_row_rides_its_base() {
        assert_eq!(expand_cell("T1-T4, T12"), vec![1, 2, 3, 4, 12]);
        assert_eq!(expand_cell(" T7 "), vec![7]);
        assert_eq!(expand_cell(""), Vec::<u32>::new());
        // `T2a` has a row but is never claimed on its own -- it rides `T2`.
        assert!(tasks_in_one_milestone(&real()).is_empty());
    }

    /// T41: the PARTITION, per milestone -- what a planner filtering by one
    /// milestone needs, and what `claims` flattens away. Ranges expand by
    /// `expand_cell`'s grammar, an empty cell is a declared milestone with no
    /// tasks, and a spec with no milestone row has none (V15's opt-in).
    #[test]
    fn milestones_name_each_partition_in_file_order() {
        assert_eq!(
            milestones(PARTITIONED),
            vec![
                ("M2".to_owned(), vec![4]),
                ("M1".to_owned(), vec![1, 2, 3, 7]),
                ("M3".to_owned(), vec![]),
            ]
        );
        assert!(milestones("## \u{a7}T TASKS\n\nT1|.|x|-\n").is_empty());
    }

    /// V53: the version a milestone ships as, read from its scope cell.
    /// The FIRST phrase wins, so a scope recording a MOVE names the rung it
    /// moved TO -- the shape this repo's own M9 row is written in.
    #[test]
    fn ships_reads_the_version_each_milestone_names() {
        let text = "## \u{a7}T TASKS\n\n\
            | M9 | hard; ships as `0.8.0`, MOVED from `0.7.0` | T1 | ok |\n\
            | M2 | the gate | T2 | ok |\n\
            | M4 | adoption; ships as `0.5.0` | T3 | ok |\n";
        assert_eq!(
            ships(text),
            vec![
                ("M9".to_owned(), Some("0.8.0".to_owned())),
                ("M2".to_owned(), None),
                ("M4".to_owned(), Some("0.5.0".to_owned())),
            ]
        );
    }

    /// The companion (V18): a version NOT introduced by the phrase is not a
    /// ship version, and neither is an empty or unclosed pair of backticks.
    /// Reading any backticked version would turn a row that merely MENTIONS
    /// `0.7.0` into one that ships as it.
    #[test]
    fn ships_rejects_what_the_phrase_does_not_name() {
        let text = "## \u{a7}T TASKS\n\n\
            | M1 | moved from `0.7.0` | T1 | ok |\n\
            | M2 | ships as `` | T2 | ok |\n\
            | M3 | ships as `0.9.0 | T3 | ok |\n";
        assert_eq!(
            ships(text),
            vec![
                ("M1".to_owned(), None),
                ("M2".to_owned(), None),
                ("M3".to_owned(), None),
            ]
        );
        assert!(ships("## \u{a7}T TASKS\n\nT1|.|x|-\n").is_empty());
    }

    /// B43: a table HEADER naming its first column `M` is not a milestone,
    /// and neither is a row opening on a word that starts with M. Measured
    /// in a fleet spec, whose §T header read as a milestone called `M`.
    #[test]
    fn a_header_named_m_is_not_a_milestone() {
        let text = "## \u{a7}T TASKS\n\n\
            | M | capability | ids | gate to exit |\n|---|---|---|---|\n\
            | M12 | real; ships as `1.0.0` | T1 | ok |\n\
            | Metric | value | T2 | - |\nT1|.|one|-\nT2|.|two|-\n";
        assert_eq!(milestones(text), vec![("M12".to_owned(), vec![1])]);
        assert_eq!(
            ships(text),
            vec![("M12".to_owned(), Some("1.0.0".to_owned()))]
        );
    }

    /// The companion: a header alone is no opt-in, so V15 stays silent on a
    /// spec whose only `| M` line is the header of a table with no rows.
    #[test]
    fn a_header_alone_does_not_opt_into_v15() {
        let text = "## \u{a7}T TASKS\n\n\
            | M | capability | ids | gate |\n|---|---|---|---|\nT1|.|one|-\n";
        assert!(!uses_milestones(text));
        assert_eq!(tasks_in_one_milestone(text), Vec::<Violation>::new());
    }

    /// `claims` is the partition flattened, so the two cannot drift (V7).
    #[test]
    fn claims_is_the_partition_flattened() {
        let flat: Vec<u32> = milestones(PARTITIONED)
            .into_iter()
            .flat_map(|(_, t)| t)
            .collect();
        assert_eq!(claims(PARTITIONED), flat);
    }

    /// Out of id order on purpose, with a range, a list and an empty cell.
    const PARTITIONED: &str = "## \u{a7}T TASKS\n\n\
        | id | scope | tasks | done-when |\n|----|-------|-------|-----------|\n\
        | M2 | second | T4 | shipped |\n| M1 | first | T1-T3, T7 | shipped |\n\
        | M3 | later |  | - |\n";

    fn records(pairs: &[(&str, &str)]) -> Vec<Record> {
        pairs
            .iter()
            .map(|(i, m)| ((*i).to_owned(), (*m).to_owned()))
            .collect()
    }

    /// V16, planted: the record is stripped out of the body that carried it.
    #[test]
    fn v16_rejects_a_record_that_was_edited_away() {
        let want = records(&[("V1", "a rule")]);
        assert!(records_survive(&real(), &want).is_empty(), "companion");
        let stripped = real().replace("V1: **a rule.**", "V1: **a thing.**");
        assert!(
            records_survive(&stripped, &want)
                .iter()
                .any(|v| v.msg.contains("V1 lost")),
            "{:?}",
            records_survive(&stripped, &want)
        );
    }

    /// The body is SCOPED to its own declaration. A marker that survived only
    /// by moving to a different rule has not survived: the decision it
    /// documented now hangs off something that never made it.
    #[test]
    fn a_record_that_moved_to_another_rule_does_not_count() {
        let moved = real()
            .replace("V1: **a rule.** cited by T1.", "V1: **moved.**")
            .replace("V3: **a gap", "V3: **a rule.** **a gap");
        let want = records(&[("V1", "a rule")]);
        assert!(!records_survive(&moved, &want).is_empty());
    }

    #[test]
    fn a_records_file_parses_with_comments_and_spaces() {
        let got = parse_records("# a note\n\nT6   DROPPED\nV24  a built pkg\n");
        assert_eq!(got, records(&[("T6", "DROPPED"), ("V24", "a built pkg")]));
    }

    /// V25, planted: a status outside the set. This is the rule the host
    /// checker had and microlith did not (B4), so it gets the same treatment
    /// as the rest -- a plant and a companion.
    #[test]
    fn v25_rejects_a_status_outside_the_set() {
        let bad = real().replace("T1|x|a task|V1", "T1|q|a task|V1");
        let got = statuses_valid(&bad);
        assert!(
            got.iter().any(|v| v.msg.contains("T1 has status `q`")),
            "{got:?}"
        );
        assert!(got.iter().any(|v| v.line > 0), "names the line: {got:?}");
    }

    /// The companion: all three real statuses are accepted, so the guard
    /// cannot pass by rejecting every row.
    #[test]
    fn v25_accepts_every_status_the_format_allows() {
        assert!(statuses_valid(&real()).is_empty(), "the fixture is clean");
        for s in STATUSES {
            let text = format!("## \u{a7}T TASKS\nT1|{s}|a task|V1\n");
            assert!(statuses_valid(&text).is_empty(), "rejected `{s}`");
        }
    }

    /// A milestone row has no status field and must not be read as though it
    /// did -- it opens with `|`, so it is not a task row at all.
    #[test]
    fn a_milestone_row_is_not_checked_for_a_status() {
        let text = "## \u{a7}T TASKS\n| M1 | scope | T1 | done |\n";
        assert!(statuses_valid(text).is_empty());
    }

    /// The classification is pinned, because it is advice about what an
    /// agent may do UNATTENDED and it regressed once already (B5). A
    /// direction is Mechanical only where the tool computes the single
    /// correct edit.
    #[test]
    fn only_computable_directions_are_mechanical() {
        let mech =
            |v: &[Violation]| v.first().is_some_and(Violation::is_mechanical);
        // The tool knows the header text, the order, and the sort key.
        // An ITEM with no header, since T15: bare prose is no longer a
        // violation at all, so a fixture without one proves nothing.
        assert!(mech(&sections_ordered("B1|d|c|f\n")), "V11");
        let unsorted = real().replace(
            "T1|x|a task|V1\nT2|.|another|V3",
            "T2|.|another|V3\nT1|x|a task|V1",
        );
        assert!(mech(&rows_sorted(&unsorted)), "V14");

        // These need a choice the tool cannot make.
        let dup = real().replace("V3: **a gap", "V1: **a gap");
        assert!(!mech(&ids_unique(&dup)), "V12 picks which id survives");
        let dangling = real().replace("T1|x|a task|V1", "T1|x|a task|V99");
        assert!(!mech(&citations_resolve(&dangling)), "V13 guesses intent");
        let bad = real().replace("T1|x|a task|V1", "T1|q|a task|V1");
        assert!(!mech(&statuses_valid(&bad)), "V25 knows the work, not us");
    }

    #[test]
    fn a_citation_is_found_next_to_punctuation() {
        let found = cited("cites (V21,V22) and V13. not Vx or V");
        assert_eq!(found, vec!["V21", "V22", "V13"]);
    }

    /// A slash-qualified id belongs to the named repository, not this one.
    /// The local id beside it must still be checked, and punctuation after a
    /// foreign citation must not change that classification.
    #[test]
    fn a_foreign_slash_citation_is_not_a_local_citation() {
        let found = cited("microlith/V14 and `sherd/V9`, xenolith/V21; V99");
        assert_eq!(found, vec!["V99"]);
        assert!(citations_resolve(
            "## \u{a7}V INVARIANTS\nV1: cites microlith/V14 and `sherd/V9`.\n"
        )
        .is_empty());
    }

    /// B45: a slash LIST of local ids is local. #69 dropped any token whose
    /// last segment is an id, so `V104/V105` vanished whole and a dangling
    /// `V104` went unreported. Foreign means the FIRST segment names a repo.
    #[test]
    fn a_slash_list_of_local_ids_is_local() {
        assert_eq!(cited("Mirrors the V104/V105 split"), vec!["V104", "V105"]);
        assert_eq!(cited("(sibling V25/V28/V30)"), vec!["V25", "V28", "V30"]);
        assert_eq!(cited("lives here (C2/V17)"), vec!["V17"]);
        assert_eq!(
            cited("C5a/V2, EMA/V203 and `nix:V15`/V20"),
            vec!["V2", "V203", "V20"]
        );
        assert_eq!(cited("microlith/V14/V15 and V9"), vec!["V9"]);
        assert!(
            !citations_resolve("## \u{a7}V INVARIANTS\nV1: mirrors V104/V1.\n")
                .is_empty()
        );
    }

    /// V13's boundary, planted from the three shapes that actually fired on
    /// this checker's first real run (B3): an example command, the rule's own
    /// illustration, and a qualified cross-project reference.
    #[test]
    fn a_backticked_mention_is_a_literal_not_a_citation() {
        assert!(cited("`grep V47` returned a fragment").is_empty());
        assert!(cited("a dangling `V99` points at nothing").is_empty());
        assert!(cited("name the repo (`itok's V82`)").is_empty());
    }

    /// ...and the boundary must not swallow real citations sharing a line
    /// with backticked text, which is the common case in this very spec.
    #[test]
    fn a_citation_beside_backticks_still_counts() {
        let line = "V5: the cap in `format.rs` is measured (V21), not taste";
        assert_eq!(cited(line), vec!["V5", "V21"]);
    }

    #[test]
    #[allow(clippy::too_many_lines)]
    fn milestone_needs_accept_a_dag_and_reject_unknown_or_cycle() {
        let good = "## \u{a7}T TASKS\n| id | scope | needs | tasks | done-when |\n|---|---|---|---|---|\n| M1 | one | - | T1 | done |\n| M2 | two | M1 | T2 | done |\n";
        assert!(milestone_dependencies_valid(good).is_empty());
        let bad = good.replace("M1 | T2", "M9 | T2");
        assert!(
            milestone_dependencies_valid(&bad)
                .iter()
                .any(|v| v.msg.contains("unknown"))
        );
        let cycle = good.replace("| one | - |", "| one | M2 |");
        assert!(
            milestone_dependencies_valid(&cycle)
                .iter()
                .any(|v| v.msg.contains("cycle"))
        );

        let ancestor = cycle.replace(
            "| M2 | two | M1 | T2 | done |",
            "| M2 | two | M1 | T2 | done |\n| M3 | three | M2 | T3 | done |",
        );
        let ancestor_violations = milestone_dependencies_valid(&ancestor);
        assert!(
            ancestor_violations
                .iter()
                .any(|v| v.msg == "milestone M3 depends on a dependency cycle")
        );
        assert!(
            !ancestor_violations
                .iter()
                .any(|v| v.msg == "milestone dependency cycle includes M3")
        );
    }

    #[test]
    fn legacy_milestones_still_claim_their_tasks() {
        let text = "## \u{a7}T TASKS\n| id | scope | tasks | done-when |\n|---|---|---|---|\n| M1 | one | T1 | done |\n";
        assert_eq!(milestones(text), vec![("M1".to_owned(), vec![1])]);
        assert!(milestone_dependencies_valid(text).is_empty());
    }

    #[test]
    fn needs_is_read_only_from_the_milestone_header_cells() {
        let text = "The optional column is `| needs |`.\n\n\
            | id | scope |needs| tasks | done-when |\n|---|---|---|---|---|\n\
            | M1 | one | M9 | T1 | done |\n";
        assert!(has_needs_column(text));
        assert_eq!(milestones(text), vec![("M1".to_owned(), vec![1])]);
        assert_eq!(needs(text), vec![("M1".to_owned(), vec!["M9".to_owned()])]);
        assert_eq!(milestone_dependencies_valid(text).len(), 1);

        let unrelated = "| id | scope | needs | tasks | done-when |\n|---|---|---|---|---|\n\
            | X1 | note | M9 | T1 | done |\n\
            | id | scope | tasks | done-when |\n|---|---|---|---|\n\
            | M1 | one | T1 | done |\n";
        assert!(!has_needs_column(unrelated));
        assert_eq!(milestones(unrelated), vec![("M1".to_owned(), vec![1])]);
    }
}
