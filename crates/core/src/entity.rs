//! Who or what an item belongs to: a person, a vehicle, a company, a property, a pet or a
//! digital asset. Kinds are guessed from names (plates, legal suffixes, domains) and from type
//! templates; the user can always change them.
use crate::model::{Item, Kind};

pub type EntityId = i64;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub enum EntityKind {
    #[default]
    Person,
    Vehicle,
    Company,
    Property,
    Pet,
    Digital,
    Other,
}

impl EntityKind {
    pub const ALL: [EntityKind; 7] = [EntityKind::Person, EntityKind::Vehicle, EntityKind::Company, EntityKind::Property, EntityKind::Pet, EntityKind::Digital, EntityKind::Other];

    pub fn id(self) -> &'static str {
        match self {
            EntityKind::Person => "person",
            EntityKind::Vehicle => "vehicle",
            EntityKind::Company => "company",
            EntityKind::Property => "property",
            EntityKind::Pet => "pet",
            EntityKind::Digital => "digital",
            EntityKind::Other => "other",
        }
    }

    pub fn from_id(s: &str) -> Option<EntityKind> {
        let s = s.trim().to_ascii_lowercase();
        EntityKind::ALL.into_iter().find(|k| k.id() == s)
    }

    pub fn label(self) -> String {
        match self {
            EntityKind::Person => i18n::t!("core.entity.person"),
            EntityKind::Vehicle => i18n::t!("core.entity.vehicle"),
            EntityKind::Company => i18n::t!("core.entity.company"),
            EntityKind::Property => i18n::t!("core.entity.property"),
            EntityKind::Pet => i18n::t!("core.entity.pet"),
            EntityKind::Digital => i18n::t!("core.entity.digital"),
            EntityKind::Other => i18n::t!("core.entity.other"),
        }
    }

    /// What the `ident` field holds for this kind (plate, tax id, address, URL), if anything.
    pub fn ident_label(self) -> Option<String> {
        match self {
            EntityKind::Person => Some(i18n::t!("core.entity.ident.person")),
            EntityKind::Vehicle => Some(i18n::t!("core.entity.ident.vehicle")),
            EntityKind::Company => Some(i18n::t!("core.entity.ident.company")),
            EntityKind::Property => Some(i18n::t!("core.entity.ident.property")),
            EntityKind::Digital => Some(i18n::t!("core.entity.ident.digital")),
            EntityKind::Pet | EntityKind::Other => None,
        }
    }

    /// What the `detail` field holds (make and model, species, provider), if anything.
    pub fn detail_label(self) -> Option<String> {
        match self {
            EntityKind::Vehicle => Some(i18n::t!("core.entity.detail.vehicle")),
            EntityKind::Pet => Some(i18n::t!("core.entity.detail.pet")),
            EntityKind::Digital => Some(i18n::t!("core.entity.detail.digital")),
            EntityKind::Other => Some(i18n::t!("core.entity.detail.other")),
            _ => None,
        }
    }

    pub fn has_year(self) -> bool {
        matches!(self, EntityKind::Vehicle | EntityKind::Pet)
    }

    pub fn has_country(self) -> bool {
        matches!(self, EntityKind::Company | EntityKind::Person)
    }
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Entity {
    pub id: EntityId,
    pub kind: EntityKind,
    pub name: String,
    /// Plate, tax id (NIT / EIN), address, URL, ID number.
    pub ident: String,
    /// Make and model, species, provider.
    pub detail: String,
    /// Model year, year of birth.
    pub year: Option<i32>,
    pub country: String,
    pub notes: String,
    pub created: i64,
    pub updated: i64,
    /// Id of its card in the shared registry of the Otherwise apps, once synced
    /// ([`crate::sync::DETACHED`] after the card was deleted there).
    pub shared: Option<String>,
    /// Kept for the record (a sold car, a closed company): out of the sidebar, sections and
    /// pickers; its items and links stay.
    pub archived: bool,
}

impl Entity {
    pub fn new(kind: EntityKind, name: impl Into<String>) -> Entity {
        let name = name.into();
        let ident = if kind == EntityKind::Vehicle { plate_in(&name).unwrap_or_default() } else { String::new() };
        Entity { kind, name, ident, ..Default::default() }
    }
}

/// A link between two entities: Juan → Otherwise SAS (owner), Juan → Mazda (owner).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Relation {
    pub id: i64,
    pub from: EntityId,
    pub to: EntityId,
    pub role: Role,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, PartialOrd, Ord)]
pub enum Role {
    #[default]
    Owner,
    Member,
    Manager,
    Family,
    Uses,
    Other,
}

impl Role {
    pub const ALL: [Role; 6] = [Role::Owner, Role::Member, Role::Manager, Role::Family, Role::Uses, Role::Other];

    pub fn id(self) -> &'static str {
        match self {
            Role::Owner => "owner",
            Role::Member => "member",
            Role::Manager => "manager",
            Role::Family => "family",
            Role::Uses => "uses",
            Role::Other => "other",
        }
    }

    pub fn from_id(s: &str) -> Role {
        Role::ALL.into_iter().find(|r| r.id() == s.trim()).unwrap_or(Role::Other)
    }

    pub fn label(self) -> String {
        match self {
            Role::Owner => i18n::t!("core.role.owner"),
            Role::Member => i18n::t!("core.role.member"),
            Role::Manager => i18n::t!("core.role.manager"),
            Role::Family => i18n::t!("core.role.family"),
            Role::Uses => i18n::t!("core.role.uses"),
            Role::Other => i18n::t!("core.role.other"),
        }
    }
}

/// What `e` owns through ownership links, at any depth (Juan → Otherwise SAS → the company
/// car), nearest first, without `e` itself; cycles are cut.
pub fn owned_through(e: EntityId, rels: &[Relation]) -> Vec<EntityId> {
    let mut out: Vec<EntityId> = Vec::new();
    let mut frontier = vec![e];
    while let Some(x) = frontier.pop() {
        for r in rels.iter().filter(|r| r.from == x && r.role == Role::Owner) {
            if r.to != e && !out.contains(&r.to) {
                out.push(r.to);
                frontier.insert(0, r.to);
            }
        }
    }
    out
}

/// Who owns `e` directly (people owning a company, a company owning a car).
pub fn owners_of(e: EntityId, rels: &[Relation]) -> Vec<EntityId> {
    rels.iter().filter(|r| r.to == e && r.role == Role::Owner).map(|r| r.from).collect()
}

/// Uppercase letters and digits only: `abc-123` → `ABC123`.
pub fn normalize_ident(s: &str) -> String {
    s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_uppercase).collect()
}

/// A licence plate: Colombian cars `ABC123`, motorcycles `ABC12D`, and common US-like forms
/// (`ABC1234`, `7ABC123`, `ABC-1234`, `123 ABC` is not matched: too ambiguous).
pub fn is_plate(token: &str) -> bool {
    let t = token.trim_matches(|c: char| !c.is_alphanumeric());
    if t.chars().any(|c| !(c.is_ascii_alphanumeric() || c == '-')) || t.matches('-').count() > 1 {
        return false;
    }
    let s: Vec<char> = t.chars().filter(|c| *c != '-').map(|c| c.to_ascii_uppercase()).collect();
    let letters = s.iter().take_while(|c| c.is_ascii_alphabetic()).count();
    let rest = &s[letters..];
    let all_digits = |v: &[char]| !v.is_empty() && v.iter().all(|c| c.is_ascii_digit());
    match (letters, rest.len()) {
        // ABC123, ABC1234
        (3, 3) | (3, 4) if all_digits(rest) => true,
        // ABC12D (Colombian motorcycle)
        (3, 3) => rest[..2].iter().all(|c| c.is_ascii_digit()) && rest[2].is_ascii_alphabetic(),
        // 7ABC123 (California-style)
        (0, 7) => s[0].is_ascii_digit() && s[1..4].iter().all(|c| c.is_ascii_alphabetic()) && all_digits(&s[4..]),
        _ => false,
    }
}

/// The plate inside a name (`Mazda ABC123` → `ABC123`).
pub fn plate_in(name: &str) -> Option<String> {
    name.split_whitespace().find(|w| is_plate(w)).map(normalize_ident)
}

const LEGAL_SUFFIXES: &[&str] = &["LLC", "LLP", "PLLC", "INC", "CORP", "CORPORATION", "LTD", "LTDA", "SAS", "SA", "SL", "SRL", "SARL", "SPA", "GMBH", "AG", "BV", "PTY", "EIRL", "LDA", "SAC", "SCS", "PLC"];

/// `Otherwise Technologies LLC`, `Otherwise S.A.S.`, `Acme, Inc.`.
pub fn has_legal_suffix(name: &str) -> bool {
    let words: Vec<&str> = name.split_whitespace().collect();
    words.len() > 1 && words[1..].iter().any(|w| LEGAL_SUFFIXES.contains(&normalize_ident(w).as_str()))
}

fn is_domain(name: &str) -> bool {
    !name.contains(char::is_whitespace) && !name.contains('@') && name.contains('.') && crate::rdap::normalize(name).is_some()
}

/// What a name looks like, when it says so: a plate, a legal suffix or a domain.
pub fn infer(name: &str) -> Option<EntityKind> {
    let n = name.trim();
    if n.is_empty() {
        None
    } else if has_legal_suffix(n) {
        Some(EntityKind::Company)
    } else if plate_in(n).is_some() {
        Some(EntityKind::Vehicle)
    } else if is_domain(n) {
        Some(EntityKind::Digital)
    } else {
        None
    }
}

impl Kind {
    /// Who a document of this type usually belongs to.
    pub fn entity_kind(self) -> Option<EntityKind> {
        use Kind::*;
        match self {
            Passport | NationalId | DriverLicense | Visa | ResidencePermit | Checkup | Birthday => Some(EntityKind::Person),
            Soat | Tecnomecanica | VehicleRegistration | VehicleInsurance => Some(EntityKind::Vehicle),
            WyomingReport | CamaraComercio | Rut => Some(EntityKind::Company),
            // a domain, certificate or subscription is the digital thing itself: whoever holds
            // it is a person or a company (a name that is a domain is still taken as one)
            GasInspection | Extinguisher => Some(EntityKind::Property),
            _ => None,
        }
    }
}

/// A document number with only its last 4 characters showing (`•••• 4321`): what screens and
/// the AI tools show of a person's ID.
pub fn masked(ident: &str) -> String {
    let chars: Vec<char> = ident.chars().filter(|c| c.is_alphanumeric()).collect();
    if chars.is_empty() {
        return String::new();
    }
    let tail: String = chars[chars.len().saturating_sub(4)..].iter().collect();
    format!("•••• {tail}") // i18n-ok: mask
}

impl Entity {
    /// The identifier as shown: a person's document number masked, plates and tax ids as is.
    pub fn shown_ident(&self) -> String {
        if self.kind == EntityKind::Person { masked(&self.ident) } else { self.ident.clone() }
    }
}

/// The kind an entity first taken for a person really is, when every one of its items says so
/// (an owner "Mazda" with only a SOAT and a técnico-mecánica is a vehicle). Only for entities
/// nobody described yet: no identifier or country, not linked to the shared registry.
pub fn suggest_kind(e: &Entity, items: &[&Item]) -> Option<EntityKind> {
    if e.kind != EntityKind::Person || !e.ident.trim().is_empty() || !e.country.trim().is_empty() || e.shared.is_some() || items.is_empty() {
        return None;
    }
    let first = items[0].kind.entity_kind()?;
    (first != EntityKind::Person && items.iter().all(|i| i.kind.entity_kind() == Some(first))).then_some(first)
}

/// Words that make a name of two or more words a company even without a legal suffix
/// (`Otherwise Technologies`, `Grupo Éxito`), compared folded.
const COMPANY_WORDS: &[&str] = &[
    "technologies", "technology", "tech", "holdings", "holding", "group", "grupo", "company", "compania", "corporation", "consulting", "consultores", "solutions", "soluciones", "services", "servicios", "inversiones", "asociados", "associates", "industries", "industrias", "labs", "studios", "ventures", "partners", "enterprises", "systems", "sistemas", "foundation", "fundacion", "comercializadora", "distribuidora", "constructora",
];

/// A name that reads like a company: a legal suffix (`… SAS`, `… LLC`, `S.A.`), or a business
/// word (`Otherwise Technologies`). A single word never does.
pub fn looks_like_company(name: &str) -> bool {
    let n = name.trim();
    n.split_whitespace().count() > 1 && (has_legal_suffix(n) || n.split_whitespace().any(|w| COMPANY_WORDS.contains(&key(w).as_str())))
}

/// The kind for a new entity named `name` on an item of type `item`: the name's own pattern
/// (a business word counts as a company), else the template's, else a person.
pub fn guess(name: &str, item: Option<Kind>) -> EntityKind {
    infer(name).or_else(|| looks_like_company(name).then_some(EntityKind::Company)).or(item.and_then(Kind::entity_kind)).unwrap_or(EntityKind::Person)
}

/// Lowercase without accents or other marks: `Guarín` → `guarin`, `ÉXITO` → `exito`, `Ñandú`
/// → `nandu`. Matching only; never stored.
pub fn fold(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'á' | 'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ą' => 'a',
            'é' | 'è' | 'ê' | 'ë' | 'ē' | 'ę' | 'ě' => 'e',
            'í' | 'ì' | 'î' | 'ï' | 'ī' => 'i',
            'ó' | 'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' => 'o',
            'ú' | 'ù' | 'û' | 'ü' | 'ū' | 'ů' => 'u',
            'ý' | 'ÿ' => 'y',
            'ñ' | 'ń' | 'ň' => 'n',
            'ç' | 'ć' | 'č' => 'c',
            'š' | 'ś' => 's',
            'ž' | 'ź' | 'ż' => 'z',
            'ł' => 'l',
            'ř' => 'r',
            'ď' => 'd',
            'ť' => 't',
            c => c,
        })
        .collect()
}

/// Folded letters and digits only, for identifiers and single words: `Guarín,` → `guarin`.
fn key(s: &str) -> String {
    fold(s).chars().filter(|c| c.is_alphanumeric()).collect()
}

/// The entities (any kind, archived ones left out) a typed owner may mean, best first: every
/// typed word starts a word of the name (case and accents ignored: `otherwise` finds both
/// `Otherwise SAS` and `Otherwise Technologies LLC`, `guarin` finds `Juan Guarín`), or the
/// text is (the start of) its identifier. The same name comes first, then names that start
/// with the text, then the rest, each by name.
pub fn search<'a>(entities: &'a [Entity], query: &str) -> Vec<&'a Entity> {
    let words: Vec<String> = query.split_whitespace().map(key).filter(|w| !w.is_empty()).collect();
    if words.is_empty() {
        return Vec::new();
    }
    let q = fold(query.trim());
    let qid = normalize_ident(query);
    let mut hits: Vec<(u8, String, &Entity)> = entities
        .iter()
        .filter(|e| !e.archived)
        .filter_map(|e| {
            let name = fold(e.name.trim());
            let name_words: Vec<String> = e.name.split_whitespace().map(key).filter(|w| !w.is_empty()).collect();
            let by_name = words.iter().all(|w| name_words.iter().any(|n| n.starts_with(w.as_str())));
            let by_ident = qid.chars().count() >= 3 && !e.ident.is_empty() && normalize_ident(&e.ident).starts_with(&qid);
            let rank = if name == q {
                0
            } else if by_name && name.starts_with(&q) {
                1
            } else if by_name {
                2
            } else if by_ident {
                3
            } else {
                return None;
            };
            Some((rank, name, e))
        })
        .collect();
    hits.sort_by(|a, b| (a.0, &a.1).cmp(&(b.0, &b.1)));
    hits.into_iter().map(|(_, _, e)| e).collect()
}

/// One line of the "Belongs to" suggestions: an existing owner, or a new one of a kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OwnerChoice {
    Existing(EntityId),
    New(EntityKind),
}

/// The "Belongs to" suggestions for `typed` on an item of type `item`: up to `limit` existing
/// owners of any kind ([`search`], leaving out `skip`, the item's other owners), then, unless one
/// has exactly that name, a new person and a new company (and first the kind the name or the
/// type says, when it is another: a plate is a vehicle). The second value is the line to
/// preselect: the best match, else the new owner of the kind `chosen` or the guessed one (a
/// name that reads like a company preselects *New company*).
pub fn owner_choices(entities: &[Entity], typed: &str, skip: &[EntityId], item: Option<Kind>, chosen: Option<EntityKind>, limit: usize) -> (Vec<OwnerChoice>, usize) {
    let typed = typed.trim();
    if typed.is_empty() {
        return (Vec::new(), 0);
    }
    let found: Vec<&Entity> = search(entities, typed).into_iter().filter(|e| !skip.contains(&e.id)).take(limit).collect();
    let exact = found.iter().any(|e| fold(e.name.trim()) == fold(typed));
    let mut out: Vec<OwnerChoice> = found.iter().map(|e| OwnerChoice::Existing(e.id)).collect();
    if exact {
        return (out, 0);
    }
    let want = chosen.unwrap_or_else(|| guess(typed, item));
    if !matches!(want, EntityKind::Person | EntityKind::Company) {
        out.push(OwnerChoice::New(want));
    }
    out.push(OwnerChoice::New(EntityKind::Person));
    out.push(OwnerChoice::New(EntityKind::Company));
    let pre = if found.is_empty() { out.iter().position(|c| *c == OwnerChoice::New(want)).unwrap_or(0) } else { 0 };
    (out, pre)
}

/// The existing entity a typed reference means: the same name, the same identifier (plate,
/// tax id), else the only entity with that word in its name (`ABC123` → `Mazda ABC123`).
pub fn find<'a>(entities: &'a [Entity], query: &str) -> Option<&'a Entity> {
    let q = query.trim();
    if q.is_empty() {
        return None;
    }
    let fq = fold(q);
    if let Some(e) = entities.iter().find(|e| fold(e.name.trim()) == fq) {
        return Some(e);
    }
    let nq = normalize_ident(q);
    if nq.is_empty() {
        return None;
    }
    if let Some(e) = entities.iter().find(|e| !e.ident.is_empty() && normalize_ident(&e.ident) == nq) {
        return Some(e);
    }
    let kq = key(q);
    let mut by_word = entities.iter().filter(|e| e.name.split_whitespace().any(|w| key(w) == kq));
    match (by_word.next(), by_word.next()) {
        (Some(e), None) => Some(e),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plates() {
        for p in ["ABC123", "abc123", "ABC12D", "ABC-1234", "7ABC123", "Mazda KLM456"] {
            assert!(p.split_whitespace().any(is_plate), "{p}");
        }
        for p in ["Ana", "COVID19", "Mazda3", "AB123", "ABCD123", "2027", "ABC", "12345", "A-B-C123"] {
            assert!(!is_plate(p), "{p}");
        }
        assert_eq!(plate_in("Mazda ABC123"), Some("ABC123".into()));
        assert_eq!(plate_in("moto xyz-12a"), Some("XYZ12A".into()));
    }

    #[test]
    fn inference() {
        assert_eq!(infer("Mazda ABC123"), Some(EntityKind::Vehicle));
        assert_eq!(infer("Moto ABC12D"), Some(EntityKind::Vehicle));
        assert_eq!(infer("Otherwise Technologies LLC"), Some(EntityKind::Company));
        assert_eq!(infer("Otherwise S.A.S."), Some(EntityKind::Company));
        assert_eq!(infer("Otherwise SAS"), Some(EntityKind::Company));
        assert_eq!(infer("Acme, Inc."), Some(EntityKind::Company));
        assert_eq!(infer("otherwisetech.com"), Some(EntityKind::Digital));
        assert_eq!(infer("Ana"), None);
        assert_eq!(infer("Ana María"), None);
        // a single word is a name, not a company called "SAS"
        assert_eq!(infer("Sas"), None);
        assert_eq!(guess("Ana", Some(Kind::Passport)), EntityKind::Person);
        assert_eq!(guess("Mazda", Some(Kind::Soat)), EntityKind::Vehicle);
        assert_eq!(guess("Otherwise LLC", Some(Kind::Domain)), EntityKind::Company);
        // who holds a domain is a person or a company, not a "digital" owner
        assert_eq!(guess("Juan", Some(Kind::Domain)), EntityKind::Person);
        assert_eq!(guess("vcity.io", Some(Kind::Domain)), EntityKind::Digital);
        assert_eq!(guess("Casa", None), EntityKind::Person);
        assert_eq!(Kind::Tecnomecanica.entity_kind(), Some(EntityKind::Vehicle));
        assert_eq!(Kind::Rut.entity_kind(), Some(EntityKind::Company));
        assert!(EntityKind::ALL.iter().all(|k| EntityKind::from_id(k.id()) == Some(*k)));
        assert!(Role::ALL.iter().all(|r| Role::from_id(r.id()) == *r));
    }

    #[test]
    fn masking_and_suggested_kinds() {
        assert_eq!(masked("1.020.345.678"), "•••• 5678");
        assert_eq!(masked("AB12"), "•••• AB12");
        assert_eq!(masked(""), "");
        let ana = Entity { kind: EntityKind::Person, name: "Ana".into(), ident: "1020345678".into(), ..Default::default() };
        assert_eq!(ana.shown_ident(), "•••• 5678");
        let car = Entity { kind: EntityKind::Vehicle, ident: "ABC123".into(), ..Default::default() };
        assert_eq!(car.shown_ident(), "ABC123");
        let soat = Item::new(Kind::Soat, "SOAT");
        let tecno = Item::new(Kind::Tecnomecanica, "Tecno");
        let pass = Item::new(Kind::Passport, "Pasaporte");
        let custom = Item::new(Kind::Custom, "x");
        let mazda = Entity { kind: EntityKind::Person, name: "Mazda".into(), ..Default::default() };
        assert_eq!(suggest_kind(&mazda, &[&soat, &tecno]), Some(EntityKind::Vehicle));
        assert_eq!(suggest_kind(&mazda, &[&soat, &custom]), None, "not every item says so");
        assert_eq!(suggest_kind(&mazda, &[&pass]), None);
        assert_eq!(suggest_kind(&mazda, &[]), None);
        assert_eq!(suggest_kind(&Entity { ident: "x".into(), ..mazda.clone() }, &[&soat]), None, "described by the user");
        assert_eq!(suggest_kind(&Entity { shared: Some("u".into()), ..mazda.clone() }, &[&soat]), None, "shared");
        assert_eq!(suggest_kind(&Entity { kind: EntityKind::Company, ..mazda }, &[&soat]), None);
    }

    #[test]
    fn ownership_reaches_through_companies() {
        let rel = |from, to, role| Relation { id: 0, from, to, role };
        // Juan (1) and Ana (2) own the company (3), which owns a car (4); Juan uses the moto (5)
        let rels = vec![rel(1, 3, Role::Owner), rel(2, 3, Role::Owner), rel(3, 4, Role::Owner), rel(1, 5, Role::Uses), rel(4, 1, Role::Owner)];
        assert_eq!(owned_through(1, &rels), vec![3, 4], "a cycle back to Juan is cut");
        assert_eq!(owned_through(2, &rels), vec![3, 4, 1]);
        assert!(owned_through(5, &rels).is_empty());
        assert_eq!(owners_of(3, &rels), vec![1, 2]);
    }

    #[test]
    fn search_across_kinds() {
        let mk = |id, kind, name: &str, ident: &str| Entity { id, kind, name: name.into(), ident: ident.into(), ..Default::default() };
        let es = vec![
            mk(1, EntityKind::Company, "Otherwise SAS", "901.234.567-8"),
            mk(2, EntityKind::Company, "Otherwise Technologies LLC", ""),
            mk(3, EntityKind::Person, "Juan Camilo Guarín", ""),
            mk(4, EntityKind::Person, "Camila", ""),
            mk(5, EntityKind::Vehicle, "Mazda", "ABC123"),
            Entity { archived: true, ..mk(6, EntityKind::Company, "Otherwise Old Corp", "") },
            mk(7, EntityKind::Digital, "Otherwise", ""),
        ];
        let ids = |q: &str| search(&es, q).iter().map(|e| e.id).collect::<Vec<_>>();
        // the same name first, then by name; archived ones never
        assert_eq!(ids("Otherwise"), vec![7, 1, 2]);
        assert_eq!(ids("otherwise"), vec![7, 1, 2], "case doesn't matter");
        assert_eq!(ids("tech"), vec![2], "any word, not only the first");
        assert_eq!(ids("other tech"), vec![2], "every typed word");
        assert_eq!(ids("guarin"), vec![3], "accents don't matter");
        assert_eq!(ids("GUARÍN"), vec![3]);
        assert_eq!(ids("cam"), vec![4, 3], "names starting with it first");
        assert_eq!(ids("abc-12"), vec![5], "an identifier's start");
        assert_eq!(ids("9012345"), vec![1]);
        assert_eq!(ids("ab"), Vec::<i64>::new(), "too short for an identifier");
        assert!(ids("  ").is_empty());
        assert!(ids("Luis").is_empty());
        let kinds: Vec<EntityKind> = search(&es, "otherwise").iter().map(|e| e.kind).collect();
        assert!(kinds.contains(&EntityKind::Company) && kinds.contains(&EntityKind::Digital));
    }

    #[test]
    fn belongs_to_choices() {
        use OwnerChoice::{Existing, New};
        let mk = |id, kind, name: &str| Entity { id, kind, name: name.into(), ..Default::default() };
        let es = vec![mk(1, EntityKind::Company, "Otherwise SAS"), mk(2, EntityKind::Company, "Otherwise Technologies LLC"), mk(3, EntityKind::Person, "Camila"), mk(4, EntityKind::Person, "Juan Camilo Guarín")];
        // the user's case: both companies, then a new person or company
        assert_eq!(owner_choices(&es, "Otherwise", &[], Some(Kind::Domain), None, 6), (vec![Existing(1), Existing(2), New(EntityKind::Person), New(EntityKind::Company)], 0));
        // a name that reads like a company preselects "New company"
        assert_eq!(owner_choices(&es, "Acme Technologies", &[], Some(Kind::Domain), None, 6), (vec![New(EntityKind::Person), New(EntityKind::Company)], 1));
        assert_eq!(owner_choices(&es, "Luis", &[], Some(Kind::Domain), None, 6).1, 0, "else a person");
        assert_eq!(owner_choices(&es, "Luis", &[], None, Some(EntityKind::Company), 6).1, 1, "the kind the user picked");
        // the same name: nothing new to offer
        assert_eq!(owner_choices(&es, "camila", &[], None, None, 6), (vec![Existing(3)], 0));
        // other owners of the item are not offered again; the limit holds
        assert_eq!(owner_choices(&es, "otherwise", &[1], None, None, 6).0[0], Existing(2));
        assert_eq!(owner_choices(&es, "cam", &[], None, None, 1).0, vec![Existing(3), New(EntityKind::Person), New(EntityKind::Company)]);
        // a plate or a template's kind comes first
        assert_eq!(owner_choices(&es, "Mazda ABC123", &[], Some(Kind::Soat), None, 6), (vec![New(EntityKind::Vehicle), New(EntityKind::Person), New(EntityKind::Company)], 0));
        assert!(owner_choices(&es, " ", &[], None, None, 6).0.is_empty());
    }

    #[test]
    fn companies_by_name() {
        for n in ["Otherwise SAS", "Otherwise S.A.S.", "Otherwise Technologies", "Otherwise Technologies LLC", "Acme, Inc.", "Grupo Éxito", "Acme Corp", "Siemens GmbH", "Bancolombia S.A.", "Foo Ltd"] {
            assert!(looks_like_company(n), "{n}");
            assert_eq!(guess(n, Some(Kind::Domain)), EntityKind::Company, "{n}");
        }
        for n in ["Otherwise", "Technologies", "Juan Camilo", "Ana María", "Camila"] {
            assert!(!looks_like_company(n), "{n}");
        }
        assert_eq!(guess("Otherwise", Some(Kind::Domain)), EntityKind::Person);
        // the version-2 migration's rule is unchanged: only legal suffixes
        assert_eq!(infer("Otherwise Technologies"), None);
        assert_eq!(fold("Ñandú ÉXITO Guarín"), "nandu exito guarin");
    }

    #[test]
    fn finding() {
        let mk = |id, kind, name: &str, ident: &str| Entity { id, kind, name: name.into(), ident: ident.into(), ..Default::default() };
        let es = vec![mk(1, EntityKind::Person, "Ana", ""), mk(2, EntityKind::Vehicle, "Mazda", "ABC123"), mk(3, EntityKind::Vehicle, "Moto XYZ12A", ""), mk(4, EntityKind::Person, "Ana María", ""), mk(5, EntityKind::Company, "Otherwise SAS", "901.234.567-8")];
        assert_eq!(find(&es, "ana").map(|e| e.id), Some(1));
        assert_eq!(find(&es, "abc-123").map(|e| e.id), Some(2));
        assert_eq!(find(&es, "XYZ12A").map(|e| e.id), Some(3));
        assert_eq!(find(&es, "9012345678").map(|e| e.id), Some(5));
        assert_eq!(find(&es, "María").map(|e| e.id), Some(4));
        assert_eq!(find(&es, "maria").map(|e| e.id), Some(4), "accents don't matter");
        assert_eq!(find(&es, "OTHERWISE sas").map(|e| e.id), Some(5));
        assert_eq!(find(&es, "Luis"), None);
        assert_eq!(find(&es, "  "), None);
    }
}
