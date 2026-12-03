use std::collections::{BTreeMap, VecDeque};
use std::fs::{self, File};
use std::path::Path;

use rand::Rng;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::Serialize;

use crate::calendar::{add_days, days_between, days_in_month, ymd};
use crate::catalog::write_harborline_catalog;
use crate::error::WriteError;
use crate::report::WrittenTable;

use super::sink::{TableOut, join_relative};

/// Knobs for the large Harborline run. Divisor 1 and 48 months is the full company.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarborlineProfile {
    pub seed: u64,
    pub months: u16,
    pub volume_divisor: u32,
}

impl Default for HarborlineProfile {
    fn default() -> Self {
        Self {
            seed: 7,
            months: 48,
            volume_divisor: 1,
        }
    }
}

impl HarborlineProfile {
    fn validate(&self) -> Result<(), WriteError> {
        if self.months == 0 || self.months > 120 {
            return Err(WriteError::Message(format!(
                "months must be between 1 and 120, got {}",
                self.months
            )));
        }
        if self.volume_divisor == 0 {
            return Err(WriteError::Message(
                "volume divisor must be at least 1".to_string(),
            ));
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HarborlineSummary {
    pub months: u16,
    pub volume_divisor: u32,
    pub opening_customers: u32,
    pub active_customers_end: u32,
    pub ending_employees: u32,
    pub journal_debit_cents: i64,
    pub journal_credit_cents: i64,
    pub unbalanced_entries: u32,
    pub quota_errors: u32,
    pub commission_errors: u32,
    pub partner_fee_errors: u32,
    pub payroll_errors: u32,
    pub deferred_errors: u32,
    pub web_events: u64,
    pub bookings: u64,
    pub invoices: u64,
    pub payslips: u64,
    pub cases: u64,
}

#[derive(Debug)]
pub struct HarborlineReport {
    pub tables: Vec<WrittenTable>,
    pub summary: HarborlineSummary,
}

struct Worker {
    id: String,
    canonical: String,
    sf_user: Option<String>,
    ns_emp: String,
    first: String,
    last: String,
    email: String,
    department: String,
    title: String,
    role: String,
    hire: String,
    term: Option<String>,
    manager: Option<String>,
    base_annual: i64,
}

struct Product {
    sf_id: String,
    ns_id: String,
    name: String,
    family: String,
    flagship: bool,
    service: bool,
    price: i64,
    gl: u16,
}

struct Vendor {
    id: String,
    name: String,
    category: String,
    partner_id: Option<String>,
}

struct Partner {
    id: String,
    vendor_idx: usize,
    weight: u32,
    pam_idx: usize,
    account_idx: usize,
}

struct Campaign {
    id: String,
    name: String,
    channel: String,
    owner_sf: String,
    start: String,
    end: String,
    partner_id: Option<String>,
}

/// End-of-day account state. Same-day events collapse, and churn outranks a CAM change.
#[derive(Clone)]
struct AccountSnap {
    date: String,
    account_type: &'static str,
    cam_idx: Option<usize>,
}

struct Account {
    canonical: String,
    sf_id: String,
    ns_id: Option<String>,
    name: String,
    partner_idx: Option<usize>,
    contact_id: String,
    first: String,
    last: String,
    email: String,
    industry: String,
    country: String,
    owner_idx: Option<usize>,
    cam_idx: Option<usize>,
    customer: bool,
    partner_account: bool,
    created: String,
    /// Date the NetSuite customer was opened. Empty until the account is a customer.
    customer_since: Option<String>,
    versions: Vec<AccountSnap>,
    /// True once any opportunity, open or closed, has been written for this account.
    has_opportunity: bool,
}

struct Contract {
    sf_id: String,
    account_idx: usize,
    opportunity_id: Option<String>,
    previous: Option<String>,
    start: String,
    end: String,
    original_term: i32,
    prepaid: bool,
    renewed: bool,
    canceled: bool,
}

struct Sub {
    sf_id: String,
    contract_idx: usize,
    account_idx: usize,
    product_idx: usize,
    monthly: i64,
    start: String,
    end: String,
    created: String,
    predecessor: Option<String>,
    prepaid: bool,
    original_term: i32,
    deferred: i64,
    unbilled: i64,
}

struct StackItem {
    product_idx: usize,
    monthly: i64,
    service: bool,
}

struct QuotedLine {
    product_idx: usize,
    monthly: i64,
    term_months: i32,
}

struct Outputs {
    worker: TableOut,
    payslip: TableOut,
    user: TableOut,
    account: TableOut,
    contact: TableOut,
    campaign: TableOut,
    inquiry: TableOut,
    opportunity: TableOut,
    history: TableOut,
    opportunity_line: TableOut,
    booking: TableOut,
    quota: TableOut,
    earning: TableOut,
    contract: TableOut,
    subscription: TableOut,
    product: TableOut,
    case: TableOut,
    customer: TableOut,
    item: TableOut,
    invoice: TableOut,
    invoice_line: TableOut,
    payment: TableOut,
    credit_memo: TableOut,
    vendor: TableOut,
    vendor_bill: TableOut,
    vendor_bill_line: TableOut,
    gl_account: TableOut,
    journal_entry: TableOut,
    journal_line: TableOut,
    cross_account: TableOut,
    cross_employee: TableOut,
    cross_product: TableOut,
    cross_revenue: TableOut,
}

struct World {
    rng: ChaCha8Rng,
    months: usize,
    divisor: u32,
    seed: u64,
    workers: Vec<Worker>,
    products: Vec<Product>,
    vendors: Vec<Vendor>,
    partners: Vec<Partner>,
    campaigns: Vec<Campaign>,
    accounts: Vec<Account>,
    contracts: Vec<Contract>,
    subs: Vec<Sub>,
    subs_of: Vec<Vec<usize>>,
    out: Outputs,
    dir_note: String,
    recent_visitors: VecDeque<String>,
    sdr_rr: usize,
    csr_rr: usize,
    n_acct: u64,
    n_contact: u64,
    n_inq: u64,
    n_opp: u64,
    n_hist: u64,
    n_opp_line: u64,
    n_book: u64,
    n_credit: u64,
    n_earn: u64,
    n_contract: u64,
    n_sub: u64,
    n_case: u64,
    n_invoice: u64,
    n_line: u64,
    n_pay: u64,
    n_memo: u64,
    n_bill: u64,
    n_bill_line: u64,
    n_entry: u64,
    n_jline: u64,
    n_event: u64,
    n_payslip: u64,
    n_visitor: u64,
    n_session: u64,
    web_events: u64,
    month_partner: Vec<(usize, String, i64)>,
    month_recurring: i64,
    month_new_arr: i64,
    journal_debit: i64,
    journal_credit: i64,
    unbalanced: u32,
    quota_errors: u32,
    commission_errors: u32,
    partner_fee_errors: u32,
    payroll_errors: u32,
    deferred_errors: u32,
    bookings: u64,
    invoices: u64,
    payslips: u64,
    cases: u64,
    payslip_gross: i64,
    payslip_benefits: i64,
    wage_debits: i64,
    benefit_debits: i64,
    bill_totals: i64,
    ap_credits: i64,
    tables: Vec<WrittenTable>,
    opening_customers: u32,
    opening_deferred: i64,
}

pub fn generate_harborline(
    profile: &HarborlineProfile,
    dir: &Path,
) -> Result<HarborlineReport, WriteError> {
    profile.validate()?;
    if dir.exists() && (dir.is_file() || fs::read_dir(dir)?.next().is_some()) {
        return Err(WriteError::AlreadyExists(dir.display().to_string()));
    }
    fs::create_dir_all(dir)?;
    let mut world = World::open(profile, dir)?;
    world.seed_reference_data()?;
    world.seed_opening_book()?;
    for month in 0..world.months {
        world.run_month(month)?;
    }
    world.finish(dir)
}

fn opening_logos(divisor: u32) -> u32 {
    (6_500.0 / f64::from(divisor)).round().max(1.0) as u32
}

fn target_active(month_index: usize, divisor: u32) -> u32 {
    let full = if month_index < 12 {
        6_500.0 + 1_500.0 * ((month_index + 1) as f64) / 12.0
    } else if month_index < 47 {
        8_000.0 + 7_000.0 * ((month_index - 11) as f64) / 36.0
    } else {
        15_000.0
    };
    (full / f64::from(divisor)).round().max(1.0) as u32
}

fn month_start(index: usize) -> String {
    add_months("2023-01-01", index as i32)
}

fn month_end(index: usize) -> String {
    let start = month_start(index);
    let year: i32 = start[0..4].parse().unwrap();
    let month: u32 = start[5..7].parse().unwrap();
    ymd(year, month, days_in_month(year, month))
}

fn add_months(iso: &str, months: i32) -> String {
    let year: i32 = iso[0..4].parse().unwrap();
    let month: i32 = iso[5..7].parse().unwrap();
    let day: i32 = iso[8..10].parse().unwrap();
    let zero = year * 12 + (month - 1) + months;
    let year = zero.div_euclid(12);
    let month = zero.rem_euclid(12) + 1;
    let dim = i32::try_from(days_in_month(year, month as u32)).unwrap_or(28);
    ymd(year, month as u32, day.min(dim) as u32)
}

fn month_of(date: &str) -> String {
    format!("{}-01", &date[0..7])
}

/// Whole months from `start` to `end`, using the year and month only.
fn months_between(start: &str, end: &str) -> i32 {
    let start_year: i32 = start[0..4].parse().unwrap_or(0);
    let start_month: i32 = start[5..7].parse().unwrap_or(1);
    let end_year: i32 = end[0..4].parse().unwrap_or(0);
    let end_month: i32 = end[5..7].parse().unwrap_or(1);
    (end_year * 12 + end_month) - (start_year * 12 + start_month)
}

fn item_term(service: bool) -> i32 {
    if service { 2 } else { 12 }
}

fn lost_reason(slot: i32) -> &'static str {
    match slot {
        0 => "Price",
        1 => "Timing",
        2 => "Competitor",
        _ => "No decision",
    }
}

fn employed(worker: &Worker, date: &str) -> bool {
    worker.hire.as_str() <= date && worker.term.as_ref().is_none_or(|term| term.as_str() > date)
}

fn person_status(term: &Option<String>, as_of: &str) -> &'static str {
    if term.as_ref().is_some_and(|term| term.as_str() <= as_of) {
        "deactivated"
    } else {
        "active"
    }
}

fn type_rank(kind: &str) -> u8 {
    match kind {
        "churned_customer" => 4,
        "customer" | "partner" => 3,
        _ => 1,
    }
}

/// Churn keeps the row. A fixed slice of churned customers has name and contact
/// fields overwritten with DELETED. Ids, amounts, statuses, and types stay.
fn identity_removed(churned: bool, account_idx: usize) -> bool {
    churned && account_idx % 200 == 0
}

fn ordered_versions(versions: &[AccountSnap]) -> Vec<AccountSnap> {
    let mut ordered = versions.to_vec();
    ordered.sort_by(|left, right| left.date.cmp(&right.date));
    let mut collapsed: Vec<AccountSnap> = Vec::new();
    for snap in ordered {
        if let Some(last) = collapsed.last_mut() {
            if last.date == snap.date {
                if type_rank(snap.account_type) >= type_rank(last.account_type) {
                    last.account_type = snap.account_type;
                }
                if snap.cam_idx.is_some() {
                    last.cam_idx = snap.cam_idx;
                }
                continue;
            }
        }
        collapsed.push(snap);
    }
    collapsed
}

fn scale_up(count: u32, rate: f64) -> u32 {
    let scaled = (f64::from(count) / rate).round() as u32;
    scaled.max(count)
}

impl World {
    fn open(profile: &HarborlineProfile, dir: &Path) -> Result<Self, WriteError> {
        let mut rng = ChaCha8Rng::seed_from_u64(profile.seed);
        let workers = build_roster(profile.volume_divisor, profile.months, &mut rng);
        let out = Outputs::open(dir)?;
        Ok(Self {
            rng,
            months: usize::from(profile.months),
            divisor: profile.volume_divisor,
            seed: profile.seed,
            workers,
            products: Vec::new(),
            vendors: Vec::new(),
            partners: Vec::new(),
            campaigns: Vec::new(),
            accounts: Vec::new(),
            contracts: Vec::new(),
            subs: Vec::new(),
            subs_of: Vec::new(),
            out,
            dir_note: dir.display().to_string(),
            recent_visitors: VecDeque::new(),
            sdr_rr: 0,
            csr_rr: 0,
            n_acct: 0,
            n_contact: 0,
            n_inq: 0,
            n_opp: 0,
            n_hist: 0,
            n_opp_line: 0,
            n_book: 0,
            n_credit: 0,
            n_earn: 0,
            n_contract: 0,
            n_sub: 0,
            n_case: 0,
            n_invoice: 0,
            n_line: 0,
            n_pay: 0,
            n_memo: 0,
            n_bill: 0,
            n_bill_line: 0,
            n_entry: 0,
            n_jline: 0,
            n_event: 0,
            n_payslip: 0,
            n_visitor: 0,
            n_session: 0,
            web_events: 0,
            month_partner: Vec::new(),
            month_recurring: 0,
            month_new_arr: 0,
            journal_debit: 0,
            journal_credit: 0,
            unbalanced: 0,
            quota_errors: 0,
            commission_errors: 0,
            partner_fee_errors: 0,
            payroll_errors: 0,
            deferred_errors: 0,
            bookings: 0,
            invoices: 0,
            payslips: 0,
            cases: 0,
            payslip_gross: 0,
            payslip_benefits: 0,
            wage_debits: 0,
            benefit_debits: 0,
            bill_totals: 0,
            ap_credits: 0,
            tables: Vec::new(),
            opening_customers: 0,
            opening_deferred: 0,
        })
    }

    fn seed_reference_data(&mut self) -> Result<(), WriteError> {
        self.products = product_catalog();
        self.vendors_and_partners();
        self.partner_accounts()?;
        self.campaigns()?;
        Ok(())
    }

    fn vendors_and_partners(&mut self) {
        let fixed = [
            ("Pike Cloud", "hosting"),
            ("Brightline Media", "marketing"),
            ("Maple Office", "facilities"),
            ("Lantern Software", "software"),
            ("Hale Counsel", "professional"),
            ("North Road Travel", "travel"),
        ];
        for (name, category) in fixed {
            let n = self.vendors.len() + 1;
            self.vendors.push(Vendor {
                id: format!("NS-VEN-{n:04}"),
                name: name.to_string(),
                category: category.to_string(),
                partner_id: None,
            });
        }
        let pams: Vec<usize> = self
            .workers
            .iter()
            .enumerate()
            .filter(|(_, worker)| worker.role == "pam")
            .map(|(index, _)| index)
            .collect();
        let mut names = vec![
            "Shopify".to_string(),
            "HubSpot".to_string(),
            "Vercel".to_string(),
        ];
        let stems = [
            "Northwind",
            "Bright",
            "Cedar",
            "Lumen",
            "Harbor",
            "Field",
            "Kinetic",
            "Paper",
            "Quartz",
            "Relay",
            "Summit",
            "Copper",
            "Indigo",
            "Marble",
            "Pioneer",
            "Signal",
            "Atlas",
            "Bluebird",
            "Cascade",
            "Drift",
        ];
        let tails = [
            "Commerce", "Cloud", "Labs", "Systems", "Market", "Platform", "Works", "Digital",
            "Apps", "Host",
        ];
        for stem in stems {
            for tail in tails {
                if names.len() == 200 {
                    break;
                }
                names.push(format!("{stem} {tail}"));
            }
        }
        for (index, name) in names.into_iter().enumerate() {
            let partner_id = format!("PRT-{:04}", index + 1);
            let vendor_idx = self.vendors.len();
            let n = vendor_idx + 1;
            self.vendors.push(Vendor {
                id: format!("NS-VEN-{n:04}"),
                name: name.clone(),
                category: "partner".to_string(),
                partner_id: Some(partner_id.clone()),
            });
            self.partners.push(Partner {
                id: partner_id,
                vendor_idx,
                weight: if index < 3 { 80 } else { 1 },
                pam_idx: pams[index % pams.len()],
                account_idx: 0,
            });
        }
    }

    /// Partner platforms are Salesforce accounts, so a customer can point at one.
    fn partner_accounts(&mut self) -> Result<(), WriteError> {
        const GIVEN: [&str; 12] = [
            "Avery", "Jordan", "Riley", "Casey", "Quinn", "Morgan", "Taylor", "Reese", "Parker",
            "Rowan", "Skyler", "Drew",
        ];
        const FAMILY: [&str; 12] = [
            "Nguyen", "Patel", "Garcia", "Kim", "Novak", "Silva", "Cohen", "Berg", "Okoye", "Sato",
            "Rossi", "Diallo",
        ];
        let count = self.partners.len();
        for index in 0..count {
            let name = self.vendors[self.partners[index].vendor_idx].name.clone();
            self.n_acct += 1;
            self.n_contact += 1;
            let first = GIVEN[index % GIVEN.len()].to_string();
            let last = FAMILY[index % FAMILY.len()].to_string();
            let canonical = format!("ACC-{:06}", self.n_acct);
            let sf_id = format!("SF-ACC-{:06}", self.n_acct);
            let contact_id = format!("SF-CON-{:07}", self.n_contact);
            let email = format!(
                "{}.{}@partner{}.example",
                slug(&first),
                slug(&last),
                index + 1
            );
            self.accounts.push(Account {
                canonical,
                sf_id,
                ns_id: None,
                name,
                partner_idx: None,
                contact_id,
                first,
                last,
                email,
                industry: "Technology".to_string(),
                country: "United States".to_string(),
                owner_idx: None,
                cam_idx: None,
                customer: false,
                partner_account: true,
                created: "2019-04-01".to_string(),
                customer_since: None,
                versions: vec![AccountSnap {
                    date: "2019-04-01".to_string(),
                    account_type: "partner",
                    cam_idx: None,
                }],
                has_opportunity: false,
            });
            self.subs_of.push(Vec::new());
            self.partners[index].account_idx = self.accounts.len() - 1;
        }
        Ok(())
    }

    fn campaigns(&mut self) -> Result<(), WriteError> {
        let gms: Vec<usize> = self
            .workers
            .iter()
            .enumerate()
            .filter(|(_, worker)| worker.role == "gm")
            .map(|(index, _)| index)
            .collect();
        let channels = [
            "Paid Search",
            "Paid Social",
            "Partner Marketplace",
            "Webinar",
            "Email",
            "Content",
        ];
        let mut seq = 0u64;
        for month in 0..self.months {
            for slot in 0..5 {
                seq += 1;
                let channel = channels[(month + slot) % channels.len()];
                let start = month_start(month);
                let end = add_months(&start, 3);
                let owner = gms[seq as usize % gms.len()];
                let partner_id = if channel == "Partner Marketplace" {
                    Some(self.partners[slot % 3].id.clone())
                } else {
                    None
                };
                let name = format!("{channel} {}", &start[0..7]);
                let id = format!("SF-CMP-{seq:04}");
                let owner_sf = self.sf_user(owner);
                self.campaigns.push(Campaign {
                    id: id.clone(),
                    name: name.clone(),
                    channel: channel.to_string(),
                    owner_sf: owner_sf.clone(),
                    start,
                    end,
                    partner_id: partner_id.clone(),
                });
            }
        }
        Ok(())
    }

    fn seed_opening_book(&mut self) -> Result<(), WriteError> {
        let count = opening_logos(self.divisor);
        self.opening_customers = count;
        let window = month_start(0);
        for _ in 0..count {
            let partner = self.maybe_partner();
            let cam = self.pick_role("cam", &window);
            let account_idx = self.new_account(true, partner, Some(cam), "2022-06-15")?;
            let original = self.sample_term();
            let effective = original;
            let remain = self.rng.random_range(1..=effective);
            let end = add_months(&window, remain);
            let start = add_months(&end, -effective);
            let prepaid = self.rng.random_range(0..100) < 15;
            let stack = self.sample_stack();
            let contract_idx = self.push_contract(
                account_idx,
                None,
                None,
                &start,
                &end,
                original,
                prepaid,
                false,
            );
            for item in stack {
                let sub_prepaid = prepaid && !item.service;
                let sub_end = if item.service {
                    add_months(&start, 2.min(effective))
                } else {
                    end.clone()
                };
                let mut deferred = 0;
                if sub_prepaid && start.as_str() < window.as_str() {
                    let left = months_between(&window, &sub_end).max(0);
                    deferred = item.monthly * i64::from(left);
                    self.opening_deferred += deferred;
                }
                self.push_sub(SubDraft {
                    contract_idx,
                    account_idx,
                    product_idx: item.product_idx,
                    monthly: item.monthly,
                    start: start.clone(),
                    end: sub_end,
                    created: start.clone(),
                    predecessor: None,
                    prepaid: sub_prepaid,
                    original_term: if item.service { 2 } else { original },
                    deferred,
                });
            }
        }
        if self.opening_deferred > 0 {
            self.journal(
                &window,
                "opening",
                "Opening deferred revenue",
                &[
                    JLine::plain(3200, self.opening_deferred, 0),
                    JLine::plain(2400, 0, self.opening_deferred),
                ],
            )?;
        }
        Ok(())
    }

    fn run_month(&mut self, month_index: usize) -> Result<(), WriteError> {
        let month = month_start(month_index);
        self.month_partner.clear();
        self.month_recurring = 0;
        self.month_new_arr = 0;
        self.expire(month_index)?;
        let active = self.active_logos(&month);
        let target = target_active(month_index, self.divisor);
        let need = target.saturating_sub(active);
        self.funnel(month_index, need)?;
        self.upsell(month_index)?;
        self.bill(month_index)?;
        self.partner_bills(month_index)?;
        self.payroll(month_index)?;
        self.operating_expenses(month_index)?;
        self.cases(month_index)?;
        Ok(())
    }

    fn expire(&mut self, month_index: usize) -> Result<(), WriteError> {
        let month = month_start(month_index);
        let due: Vec<usize> = self
            .contracts
            .iter()
            .enumerate()
            .filter(|(_, contract)| !contract.renewed && contract.end == month)
            .map(|(index, _)| index)
            .collect();
        for contract_idx in due {
            let renew = self.rng.random_range(0..100) < 80;
            if renew {
                self.renew(contract_idx, month_index)?;
            } else {
                self.contracts[contract_idx].renewed = false;
            }
        }
        Ok(())
    }

    fn renew(&mut self, old_idx: usize, month_index: usize) -> Result<(), WriteError> {
        let month = month_start(month_index);
        let close = close_date(month_index);
        let account_idx = self.contracts[old_idx].account_idx;
        let previous = self.contracts[old_idx].sf_id.clone();
        let previous_cam = self.accounts[account_idx].cam_idx;
        let cam = previous_cam
            .filter(|&idx| employed(&self.workers[idx], &close))
            .unwrap_or_else(|| self.pick_role("cam", &close));
        self.accounts[account_idx].cam_idx = Some(cam);
        if previous_cam != Some(cam) {
            self.push_version(account_idx, &close, "customer", Some(cam));
        }
        let original = self.sample_term();
        let prepaid = self.rng.random_range(0..100) < 15;
        let (effective, canceled) = self.effective_term(original, prepaid);
        let end = add_months(&month, effective);
        let old_products: Vec<(usize, i64, bool)> = self.subs_of[account_idx]
            .iter()
            .filter(|&&sub_idx| self.subs[sub_idx].contract_idx == old_idx)
            .map(|&sub_idx| {
                let sub = &self.subs[sub_idx];
                let service = self.products[sub.product_idx].service;
                (sub.product_idx, sub.monthly, service)
            })
            .collect();
        let mut recurring_monthly = 0i64;
        let mut tcv = 0i64;
        let mut drafts = Vec::new();
        for (product_idx, monthly, service) in old_products {
            if service {
                continue;
            }
            recurring_monthly += monthly;
            tcv += monthly * i64::from(original);
            drafts.push((product_idx, monthly));
        }
        let arr = recurring_monthly * 12;
        let partner = self.accounts[account_idx].partner_idx;
        let lines: Vec<QuotedLine> = drafts
            .iter()
            .map(|(product_idx, monthly)| QuotedLine {
                product_idx: *product_idx,
                monthly: *monthly,
                term_months: original,
            })
            .collect();
        let opp_id = self.opportunity(
            account_idx,
            "Renewal",
            true,
            arr.max(tcv),
            &close,
            cam,
            cam,
            partner,
            None,
        )?;
        self.write_lines(&opp_id, &lines)?;
        let contract_idx = self.push_contract(
            account_idx,
            Some(opp_id.clone()),
            Some(previous),
            &month,
            &end,
            original,
            prepaid,
            canceled,
        );
        self.contracts[old_idx].renewed = true;
        for (product_idx, monthly) in drafts {
            let pred = self.subs_of[account_idx].iter().rev().find_map(|&sub_idx| {
                let sub = &self.subs[sub_idx];
                if sub.contract_idx == old_idx && sub.product_idx == product_idx {
                    Some(sub.sf_id.clone())
                } else {
                    None
                }
            });
            self.push_sub(SubDraft {
                contract_idx,
                account_idx,
                product_idx,
                monthly,
                start: month.clone(),
                end: end.clone(),
                created: close.clone(),
                predecessor: pred,
                prepaid: prepaid && !self.products[product_idx].service,
                original_term: original,
                deferred: 0,
            });
        }
        self.book_and_pay(
            &opp_id,
            contract_idx,
            account_idx,
            cam,
            "Renewal",
            tcv,
            arr,
            &close,
            partner,
        )?;
        Ok(())
    }

    fn upsell(&mut self, month_index: usize) -> Result<(), WriteError> {
        let month = month_start(month_index);
        let close = close_date(month_index);
        let customers: Vec<usize> = self
            .accounts
            .iter()
            .enumerate()
            .filter(|(_, account)| account.customer && month_of(&account.created) != month)
            .map(|(index, _)| index)
            .collect();
        for account_idx in customers {
            if self.rng.random_range(0..1200) >= 15 {
                continue;
            }
            let Some(contract_idx) = self.current_contract(account_idx, &month) else {
                continue;
            };
            let have: Vec<usize> = self.subs_of[account_idx]
                .iter()
                .filter(|&&sub_idx| {
                    let sub = &self.subs[sub_idx];
                    sub.start.as_str() <= month.as_str() && month.as_str() < sub.end.as_str()
                })
                .map(|&sub_idx| self.subs[sub_idx].product_idx)
                .collect();
            let choices: Vec<usize> = self
                .products
                .iter()
                .enumerate()
                .filter(|(index, product)| !product.service && !have.contains(index))
                .map(|(index, _)| index)
                .collect();
            if choices.is_empty() {
                continue;
            }
            let product_idx = choices[self.rng.random_range(0..choices.len())];
            let end = self.contracts[contract_idx].end.clone();
            if end.as_str() <= month.as_str() {
                continue;
            }
            let monthly = self.products[product_idx].price;
            let arr = monthly * 12;
            let months_left = months_between(&month, &end).max(1);
            let tcv = monthly * i64::from(months_left);
            let cam = self.accounts[account_idx]
                .cam_idx
                .unwrap_or_else(|| self.pick_role("cam", &close));
            let partner = self.accounts[account_idx].partner_idx;
            let lines = vec![QuotedLine {
                product_idx,
                monthly,
                term_months: months_left,
            }];
            let opp_id = self.opportunity(
                account_idx,
                "Upsell",
                true,
                tcv,
                &close,
                cam,
                cam,
                partner,
                None,
            )?;
            self.write_lines(&opp_id, &lines)?;
            self.push_sub(SubDraft {
                contract_idx,
                account_idx,
                product_idx,
                monthly,
                start: month.clone(),
                end,
                created: close.clone(),
                predecessor: None,
                prepaid: false,
                original_term: months_left,
                deferred: 0,
            });
            self.book_and_pay(
                &opp_id,
                contract_idx,
                account_idx,
                cam,
                "Upsell",
                tcv,
                arr,
                &close,
                partner,
            )?;
        }
        Ok(())
    }

    fn funnel(&mut self, month_index: usize, wins: u32) -> Result<(), WriteError> {
        if wins == 0 {
            return Ok(());
        }
        let opps = scale_up(wins, 0.30);
        let leads = scale_up(opps, 0.50);
        let contacts = scale_up(leads, 0.40);
        let inquiries = scale_up(contacts, 0.60);
        let sessions = scale_up(inquiries, 0.15);
        let close = close_date(month_index);
        let month = month_start(month_index);
        let mut web = self.open_web(month_index)?;
        for session_i in 0..sessions {
            let visitor = self.visitor();
            let self_session = {
                self.n_session += 1;
                format!("WEB-SES-{:08}", self.n_session)
            };
            let campaign = self.pick_campaign(&close);
            let campaign_id = campaign.map(|index| self.campaigns[index].id.clone());
            let makes_inquiry = session_i < inquiries;
            let makes_contact = session_i < contacts;
            let makes_lead = session_i < leads;
            let makes_opp = session_i < opps;
            let won = session_i < wins;
            let (inquiry_id, contact_id, account_idx) = if makes_inquiry {
                let partner = if won { self.maybe_partner() } else { None };
                let channel = if partner.is_some() {
                    "partner"
                } else if self.rng.random_range(0..2) == 0 {
                    "chatbot"
                } else {
                    "form"
                };
                self.n_inq += 1;
                let inquiry_id = format!("SF-INQ-{:07}", self.n_inq);
                let account_idx = if makes_contact {
                    let owner = if makes_opp {
                        Some(self.next_sdr(&close))
                    } else {
                        None
                    };
                    let customer = false;
                    Some(self.new_account(customer, partner, owner, &month)?)
                } else {
                    None
                };
                let (contact_id, person_name, email) = if let Some(account_idx) = account_idx {
                    let account = &self.accounts[account_idx];
                    (
                        Some(account.contact_id.clone()),
                        Some(format!("{} {}", account.first, account.last)),
                        Some(account.email.clone()),
                    )
                } else {
                    (None, None, None)
                };
                self.write_inquiry(
                    &inquiry_id,
                    &close,
                    &visitor,
                    &self_session,
                    contact_id.as_deref(),
                    campaign_id.as_deref(),
                    partner.map(|index| self.partners[index].id.clone()),
                    channel,
                    person_name,
                    email,
                )?;
                if makes_contact && channel == "chatbot" {
                    self.chat_events(
                        &mut web,
                        &close,
                        &visitor,
                        &self_session,
                        campaign_id.as_deref(),
                        Some(&inquiry_id),
                        contact_id.as_deref(),
                    )?;
                } else if makes_contact {
                    self.event(
                        &mut web,
                        &close,
                        "form_submit",
                        &visitor,
                        &self_session,
                        "/demo",
                        campaign_id.as_deref(),
                        Some(&inquiry_id),
                        contact_id.as_deref(),
                    )?;
                }
                (Some(inquiry_id), contact_id, account_idx)
            } else {
                (None, None, None)
            };
            self.browse_events(
                &mut web,
                &close,
                &visitor,
                &self_session,
                campaign_id.as_deref(),
                inquiry_id.as_deref(),
                contact_id.as_deref(),
            )?;
            if makes_lead {
                let account_idx = account_idx.expect("a qualified contact has an account");
                let _inquiry_id = inquiry_id.expect("a qualified contact has an inquiry");
                let sdr = self.next_sdr(&close);
                let redistributed = self.rng.random_range(0..100) < 10;
                let closer = if redistributed {
                    self.next_sdr(&close)
                } else {
                    sdr
                };
                if makes_opp {
                    let partner = self.accounts[account_idx].partner_idx;
                    if won {
                        self.convert_win(account_idx, closer, sdr, &month, &close, partner)?;
                    } else {
                        let stage = self.rng.random_range(2..=5);
                        let amount = i64::from(self.rng.random_range(120_000..960_000));
                        let reason = lost_reason(self.rng.random_range(0..4));
                        self.opportunity(
                            account_idx,
                            "New",
                            false,
                            amount,
                            &close,
                            closer,
                            sdr,
                            partner,
                            Some((stage, reason)),
                        )?;
                    }
                }
            }
        }
        let (path, rows) = web.finish()?;
        self.web_events += rows as u64;
        if rows > 0 {
            self.tables.push(WrittenTable {
                relative_path: path,
                rows,
            });
        }
        Ok(())
    }

    fn convert_win(
        &mut self,
        account_idx: usize,
        closer: usize,
        sourced_by: usize,
        month: &str,
        close: &str,
        partner: Option<usize>,
    ) -> Result<(), WriteError> {
        let ns_id = self.make_ns_customer(account_idx, close)?;
        self.accounts[account_idx].ns_id = Some(ns_id);
        self.accounts[account_idx].customer = true;
        self.accounts[account_idx].customer_since = Some(close.to_string());
        let cam = self.pick_role("cam", close);
        self.accounts[account_idx].cam_idx = Some(cam);
        self.accounts[account_idx].owner_idx = Some(cam);
        self.push_version(account_idx, close, "customer", Some(cam));
        let original = self.sample_term();
        let prepaid = self.rng.random_range(0..100) < 15;
        let (effective, canceled) = self.effective_term(original, prepaid);
        let end = add_months(month, effective);
        let stack = self.sample_stack();
        let mut recurring = 0i64;
        let mut tcv = 0i64;
        for item in &stack {
            let term = if item.service {
                item_term(true).min(effective)
            } else {
                original
            };
            tcv += item.monthly * i64::from(term);
            if !item.service {
                recurring += item.monthly;
            }
        }
        let arr = recurring * 12;
        self.month_new_arr += arr;
        let lines: Vec<QuotedLine> = stack
            .iter()
            .map(|item| QuotedLine {
                product_idx: item.product_idx,
                monthly: item.monthly,
                term_months: if item.service {
                    item_term(true).min(effective)
                } else {
                    original
                },
            })
            .collect();
        let opp_id = self.opportunity(
            account_idx,
            "New",
            true,
            tcv,
            close,
            closer,
            sourced_by,
            partner,
            None,
        )?;
        self.write_lines(&opp_id, &lines)?;
        let contract_idx = self.push_contract(
            account_idx,
            Some(opp_id.clone()),
            None,
            month,
            &end,
            original,
            prepaid,
            canceled,
        );
        for item in stack {
            let service = item.service;
            let sub_end = if service {
                add_months(month, 2.min(effective))
            } else {
                end.clone()
            };
            let mut created = close.to_string();
            if !prepaid && !service && self.rng.random_range(0..100) < 4 {
                let shifted = add_days(month, 50);
                if shifted.as_str() < sub_end.as_str() {
                    created = shifted;
                }
            }
            self.push_sub(SubDraft {
                contract_idx,
                account_idx,
                product_idx: item.product_idx,
                monthly: item.monthly,
                start: month.to_string(),
                end: sub_end,
                created,
                predecessor: None,
                prepaid: prepaid && !service,
                original_term: if service { 2 } else { original },
                deferred: 0,
            });
        }
        self.book_and_pay(
            &opp_id,
            contract_idx,
            account_idx,
            closer,
            "New",
            tcv,
            arr,
            close,
            partner,
        )?;
        Ok(())
    }

    fn bill(&mut self, month_index: usize) -> Result<(), WriteError> {
        let month = month_start(month_index);
        let next = month_start(month_index + 1);
        let customers: Vec<usize> = self
            .accounts
            .iter()
            .enumerate()
            .filter(|(_, account)| account.customer)
            .map(|(index, _)| index)
            .collect();
        for account_idx in customers {
            let sub_idxs = self.subs_of[account_idx].clone();
            let mut lines: Vec<InvLine> = Vec::new();
            let mut ar = 0i64;
            let mut cr_deferred = 0i64;
            let mut cr_unbilled = 0i64;
            let mut cr_4000 = 0i64;
            let mut cr_4100 = 0i64;
            let mut dr_deferred = 0i64;
            let mut dr_unbilled = 0i64;
            for sub_idx in sub_idxs {
                let start = self.subs[sub_idx].start.clone();
                let end = self.subs[sub_idx].end.clone();
                if month.as_str() >= end.as_str() || month.as_str() < start.as_str() {
                    continue;
                }
                let created_month = month_of(&self.subs[sub_idx].created);
                let monthly = self.subs[sub_idx].monthly;
                let prepaid = self.subs[sub_idx].prepaid;
                let gl = self.products[self.subs[sub_idx].product_idx].gl;
                let product_idx = self.subs[sub_idx].product_idx;
                let item = self.products[product_idx].ns_id.clone();
                let sub_id = self.subs[sub_idx].sf_id.clone();
                if prepaid && month == start {
                    let amount = monthly * i64::from(self.subs[sub_idx].original_term);
                    self.subs[sub_idx].deferred += amount;
                    ar += amount;
                    cr_deferred += amount;
                    lines.push(InvLine {
                        sub_id: sub_id.clone(),
                        item: item.clone(),
                        amount,
                        period_start: start.clone(),
                        period_end: add_months(&start, self.subs[sub_idx].original_term),
                    });
                    self.month_recurring += amount;
                }
                if prepaid {
                    if self.subs[sub_idx].deferred < monthly {
                        self.deferred_errors += 1;
                    }
                    self.subs[sub_idx].deferred -= monthly;
                    dr_deferred += monthly;
                    if gl == 4100 {
                        cr_4100 += monthly;
                    } else {
                        cr_4000 += monthly;
                    }
                } else if month.as_str() < created_month.as_str() {
                    self.subs[sub_idx].unbilled += monthly;
                    dr_unbilled += monthly;
                    if gl == 4100 {
                        cr_4100 += monthly;
                    } else {
                        cr_4000 += monthly;
                    }
                } else {
                    let catch_up = if month == created_month {
                        let caught = self.subs[sub_idx].unbilled;
                        self.subs[sub_idx].unbilled = 0;
                        caught
                    } else {
                        0
                    };
                    let amount = monthly + catch_up;
                    ar += amount;
                    cr_unbilled += catch_up;
                    if gl == 4100 {
                        cr_4100 += monthly;
                    } else {
                        cr_4000 += monthly;
                        self.month_recurring += amount;
                    }
                    lines.push(InvLine {
                        sub_id,
                        item,
                        amount,
                        period_start: if catch_up > 0 {
                            start.clone()
                        } else {
                            month.clone()
                        },
                        period_end: next.clone(),
                    });
                }
            }
            if lines.is_empty() && ar == 0 && dr_deferred == 0 && dr_unbilled == 0 {
                continue;
            }
            let ns = self.accounts[account_idx]
                .ns_id
                .clone()
                .unwrap_or_else(|| "NS-MISSING".to_string());
            let mut journal_lines = Vec::new();
            if ar > 0 {
                journal_lines.push(JLine::customer(1200, ar, 0, ns.clone()));
            }
            if cr_deferred > 0 {
                journal_lines.push(JLine::customer(2400, 0, cr_deferred, ns.clone()));
            }
            if cr_unbilled > 0 {
                journal_lines.push(JLine::customer(1300, 0, cr_unbilled, ns.clone()));
            }
            if dr_deferred > 0 {
                journal_lines.push(JLine::customer(2400, dr_deferred, 0, ns.clone()));
            }
            if dr_unbilled > 0 {
                journal_lines.push(JLine::customer(1300, dr_unbilled, 0, ns.clone()));
            }
            if cr_4000 > 0 {
                journal_lines.push(JLine::customer(4000, 0, cr_4000, ns.clone()));
            }
            if cr_4100 > 0 {
                journal_lines.push(JLine::customer(4100, 0, cr_4100, ns.clone()));
            }
            if !journal_lines.is_empty() {
                self.journal(
                    &month,
                    "billing",
                    "Subscription billing and recognition",
                    &journal_lines,
                )?;
            }
            if lines.is_empty() {
                continue;
            }
            let total: i64 = lines.iter().map(|line| line.amount).sum();
            self.n_invoice += 1;
            let invoice_id = format!("NS-INV-{:08}", self.n_invoice);
            let due = add_days(&month, 30);
            let credit = self.rng.random_range(0..100) < 3 && cr_deferred == 0;
            let pay_roll = self.rng.random_range(0..100);
            let pay_in = if credit {
                None
            } else if pay_roll < 82 {
                Some(20u32)
            } else if pay_roll < 92 {
                Some(50)
            } else if pay_roll < 97 {
                Some(75)
            } else {
                None
            };
            let pay_date = pay_in.map(|days| add_days(&month, days));
            let last = month_end(self.months - 1);
            let paid = pay_date
                .as_ref()
                .is_some_and(|date| date.as_str() <= last.as_str());
            let status = if credit {
                "Credited"
            } else if paid {
                "Paid In Full"
            } else {
                "Open"
            };
            self.out.invoice.text(&invoice_id);
            self.out.invoice.text(&ns);
            self.out.invoice.text(&month);
            self.out.invoice.text(&due);
            self.out.invoice.text(status);
            self.out.invoice.num(total);
            self.out.invoice.end_row()?;
            self.invoices += 1;
            for line in &lines {
                self.n_line += 1;
                self.out
                    .invoice_line
                    .text(format!("NS-INL-{:08}", self.n_line));
                self.out.invoice_line.text(&invoice_id);
                self.out.invoice_line.text(&line.item);
                self.out.invoice_line.text(&line.sub_id);
                self.out.invoice_line.num(line.amount);
                self.out.invoice_line.text(&line.period_start);
                self.out.invoice_line.text(&line.period_end);
                self.out.invoice_line.end_row()?;
            }
            if let Some(partner_idx) = self.accounts[account_idx].partner_idx {
                self.month_partner.push((partner_idx, ns.clone(), total));
            }
            if credit {
                self.n_memo += 1;
                let memo_id = format!("NS-CM-{:08}", self.n_memo);
                let memo_date = add_days(&month, 12);
                self.out.credit_memo.text(memo_id);
                self.out.credit_memo.text(&ns);
                self.out.credit_memo.text(&invoice_id);
                self.out.credit_memo.text(&memo_date);
                self.out.credit_memo.num(total);
                self.out.credit_memo.end_row()?;
                self.journal(
                    &memo_date,
                    "credit_memo",
                    "Concession",
                    &[
                        JLine::customer(4200, total, 0, ns.clone()),
                        JLine::customer(1200, 0, total, ns),
                    ],
                )?;
            } else if paid {
                let pay_date = pay_date.unwrap();
                self.n_pay += 1;
                self.out.payment.text(format!("NS-PMT-{:08}", self.n_pay));
                self.out.payment.text(&ns);
                self.out.payment.text(&invoice_id);
                self.out.payment.text(&pay_date);
                self.out.payment.num(total);
                self.out.payment.end_row()?;
                self.journal(
                    &pay_date,
                    "payment",
                    "Customer payment",
                    &[
                        JLine::customer(1000, total, 0, ns.clone()),
                        JLine::customer(1200, 0, total, ns),
                    ],
                )?;
            }
        }
        Ok(())
    }

    fn partner_bills(&mut self, month_index: usize) -> Result<(), WriteError> {
        let month = month_start(month_index);
        let mut grouped: BTreeMap<usize, Vec<(String, i64)>> = BTreeMap::new();
        for (partner_idx, customer, amount) in self.month_partner.drain(..) {
            grouped
                .entry(partner_idx)
                .or_default()
                .push((customer, amount));
        }
        let pay_date = add_months(&month, 1);
        let last = month_end(self.months - 1);
        let pay = pay_date.as_str() <= last.as_str();
        for (partner_idx, hits) in grouped {
            let mut lines = Vec::new();
            let mut fee_sum = 0i64;
            for (customer, amount) in hits {
                let fee = amount / 10;
                if fee == 0 {
                    continue;
                }
                fee_sum += fee;
                lines.push(VLine {
                    gl: 5000,
                    amount: fee,
                    campaign: None,
                    customer: Some(customer),
                    memo: "Partner referral fee".to_string(),
                });
            }
            if fee_sum == 0 {
                continue;
            }
            let expected: i64 = lines.iter().map(|line| line.amount).sum();
            if expected != fee_sum {
                self.partner_fee_errors += 1;
            }
            let vendor_idx = self.partners[partner_idx].vendor_idx;
            self.vendor_bill(
                vendor_idx,
                &month,
                lines,
                if pay { Some(pay_date.clone()) } else { None },
            )?;
        }
        Ok(())
    }

    fn payroll(&mut self, month_index: usize) -> Result<(), WriteError> {
        let end = month_end(month_index);
        let mut by_dept: BTreeMap<String, (i64, i64)> = BTreeMap::new();
        for worker in &self.workers {
            if !employed(worker, &end) {
                continue;
            }
            let gross = worker.base_annual / 12;
            let benefits = gross * 22 / 100;
            self.n_payslip += 1;
            self.out
                .payslip
                .text(format!("WD-PAY-{:08}", self.n_payslip));
            self.out.payslip.text(&worker.id);
            self.out.payslip.text(&end);
            self.out.payslip.num(gross);
            self.out.payslip.num(benefits);
            self.out.payslip.end_row()?;
            self.payslips += 1;
            self.payslip_gross += gross;
            self.payslip_benefits += benefits;
            let entry = by_dept.entry(worker.department.clone()).or_insert((0, 0));
            entry.0 += gross;
            entry.1 += benefits;
        }
        let mut lines = Vec::new();
        let mut cash = 0i64;
        for (department, (gross, benefits)) in by_dept {
            lines.push(JLine::dept(6200, gross, 0, department.clone()));
            lines.push(JLine::dept(6300, benefits, 0, department));
            cash += gross + benefits;
            self.wage_debits += gross;
            self.benefit_debits += benefits;
        }
        if cash > 0 {
            lines.push(JLine::plain(1000, 0, cash));
            self.journal(&end, "payroll", "Payroll and benefits", &lines)?;
        }
        Ok(())
    }

    fn operating_expenses(&mut self, month_index: usize) -> Result<(), WriteError> {
        let month = month_start(month_index);
        let end = month_end(month_index);
        let headcount = self
            .workers
            .iter()
            .filter(|worker| employed(worker, &end))
            .count() as i64;
        let gtm = self
            .workers
            .iter()
            .filter(|worker| {
                employed(worker, &end)
                    && matches!(worker.role.as_str(), "sdr" | "cam" | "pam" | "gm")
            })
            .count() as i64;
        let hosting = self.month_recurring * 3 / 100;
        if hosting > 0 {
            self.vendor_bill(
                0,
                &month,
                vec![VLine::simple(5100, hosting, "Hosting")],
                Some(month.clone()),
            )?;
        }
        if self.month_new_arr > 0 {
            let spend = self.month_new_arr * 8 / 100;
            let active: Vec<usize> = self
                .campaigns
                .iter()
                .enumerate()
                .filter(|(_, campaign)| {
                    campaign.start.as_str() <= month.as_str()
                        && month.as_str() < campaign.end.as_str()
                })
                .map(|(index, _)| index)
                .collect();
            if spend > 0 && !active.is_empty() {
                let each = spend / active.len() as i64;
                let mut lines = Vec::new();
                let mut left = spend;
                for (offset, index) in active.iter().enumerate() {
                    let amount = if offset + 1 == active.len() {
                        left
                    } else {
                        each
                    };
                    left -= amount;
                    if amount == 0 {
                        continue;
                    }
                    lines.push(VLine {
                        gl: 6400,
                        amount,
                        campaign: Some(self.campaigns[*index].id.clone()),
                        customer: None,
                        memo: "Campaign spend".to_string(),
                    });
                }
                if !lines.is_empty() {
                    self.vendor_bill(1, &month, lines, Some(month.clone()))?;
                }
            }
        }
        let facilities = 40_000 * headcount;
        let software = 15_000 * headcount;
        let professional = self.fixed(4_000_000);
        let travel = 30_000 * gtm;
        let bills = [
            (2usize, 6600u16, facilities, "Facilities"),
            (3, 6500, software, "Internal software"),
            (4, 6700, professional, "Professional services"),
            (5, 6800, travel, "Travel and entertainment"),
        ];
        for (vendor, gl, amount, memo) in bills {
            if amount > 0 {
                self.vendor_bill(
                    vendor,
                    &month,
                    vec![VLine::simple(gl, amount, memo)],
                    Some(month.clone()),
                )?;
            }
        }
        Ok(())
    }

    fn cases(&mut self, month_index: usize) -> Result<(), WriteError> {
        let month = month_start(month_index);
        let customers: Vec<usize> = self
            .accounts
            .iter()
            .enumerate()
            .filter(|(_, account)| account.customer)
            .map(|(index, _)| index)
            .collect();
        if customers.is_empty() {
            return Ok(());
        }
        let count = (customers.len() * 8 / 100).max(1);
        for _ in 0..count {
            let account_idx = customers[self.rng.random_range(0..customers.len())];
            let owner = self.next_csr(&month);
            self.n_case += 1;
            let case_id = format!("SF-CSE-{:07}", self.n_case);
            let opened = close_date(month_index);
            let closed = if self.rng.random_range(0..100) < 70 {
                Some(add_days(&opened, self.rng.random_range(1..21)))
            } else {
                None
            };
            let status = if closed.is_some() { "Closed" } else { "Open" };
            let subject = CASE_SUBJECTS[self.rng.random_range(0..CASE_SUBJECTS.len())];
            let contact = self.accounts[account_idx].contact_id.clone();
            let account = self.accounts[account_idx].sf_id.clone();
            let owner_sf = self.sf_user(owner);
            self.out.case.text(case_id);
            self.out.case.text(account);
            self.out.case.text(contact);
            self.out.case.text(owner_sf);
            self.out.case.text(opened);
            self.out.case.maybe(closed);
            self.out.case.text(status);
            self.out.case.text(subject);
            self.out.case.end_row()?;
            self.cases += 1;
        }
        Ok(())
    }
}

struct SubDraft {
    contract_idx: usize,
    account_idx: usize,
    product_idx: usize,
    monthly: i64,
    start: String,
    end: String,
    created: String,
    predecessor: Option<String>,
    prepaid: bool,
    original_term: i32,
    deferred: i64,
}

struct InvLine {
    sub_id: String,
    item: String,
    amount: i64,
    period_start: String,
    period_end: String,
}

struct VLine {
    gl: u16,
    amount: i64,
    campaign: Option<String>,
    customer: Option<String>,
    memo: String,
}

impl VLine {
    fn simple(gl: u16, amount: i64, memo: &str) -> Self {
        Self {
            gl,
            amount,
            campaign: None,
            customer: None,
            memo: memo.to_string(),
        }
    }
}

struct JLine {
    gl: u16,
    debit: i64,
    credit: i64,
    department: Option<String>,
    worker: Option<String>,
    customer: Option<String>,
    campaign: Option<String>,
}

impl JLine {
    fn plain(gl: u16, debit: i64, credit: i64) -> Self {
        Self {
            gl,
            debit,
            credit,
            department: None,
            worker: None,
            customer: None,
            campaign: None,
        }
    }

    fn customer(gl: u16, debit: i64, credit: i64, customer: String) -> Self {
        Self {
            customer: Some(customer),
            ..Self::plain(gl, debit, credit)
        }
    }

    fn dept(gl: u16, debit: i64, credit: i64, department: String) -> Self {
        Self {
            department: Some(department),
            ..Self::plain(gl, debit, credit)
        }
    }
}

const CASE_SUBJECTS: [&str; 4] = [
    "Billing question",
    "Login help",
    "Data export",
    "Feature request",
];
const PAGES: [&str; 6] = [
    "/",
    "/pricing",
    "/product/relay",
    "/product/insight",
    "/customers",
    "/demo",
];

impl World {
    fn sf_user(&self, index: usize) -> String {
        self.workers[index]
            .sf_user
            .clone()
            .unwrap_or_else(|| "SF-USR-NONE".to_string())
    }

    fn ns_emp(&self, index: usize) -> String {
        self.workers[index].ns_emp.clone()
    }

    fn fixed(&self, cents: i64) -> i64 {
        let scaled = cents / i64::from(self.divisor);
        if cents > 0 { scaled.max(1) } else { 0 }
    }

    fn active_logos(&self, month: &str) -> u32 {
        let mut seen = vec![false; self.accounts.len()];
        let mut count = 0u32;
        for sub in &self.subs {
            if sub.start.as_str() <= month && month < sub.end.as_str() && !seen[sub.account_idx] {
                seen[sub.account_idx] = true;
                count += 1;
            }
        }
        count
    }

    fn pool(&self, role: &str, date: &str) -> Vec<usize> {
        let active: Vec<usize> = self
            .workers
            .iter()
            .enumerate()
            .filter(|(_, worker)| worker.role == role && employed(worker, date))
            .map(|(index, _)| index)
            .collect();
        if !active.is_empty() {
            return active;
        }
        self.workers
            .iter()
            .enumerate()
            .filter(|(_, worker)| worker.role == role)
            .map(|(index, _)| index)
            .collect()
    }

    fn pick_role(&mut self, role: &str, date: &str) -> usize {
        let pool = self.pool(role, date);
        pool[self.rng.random_range(0..pool.len())]
    }

    fn next_sdr(&mut self, date: &str) -> usize {
        let pool = self.pool("sdr", date);
        let index = pool[self.sdr_rr % pool.len()];
        self.sdr_rr += 1;
        index
    }

    fn next_csr(&mut self, date: &str) -> usize {
        let pool = self.pool("csr", date);
        let index = pool[self.csr_rr % pool.len()];
        self.csr_rr += 1;
        index
    }

    fn maybe_partner(&mut self) -> Option<usize> {
        if self.rng.random_range(0..100) >= 25 {
            return None;
        }
        let total: u32 = self.partners.iter().map(|partner| partner.weight).sum();
        let mut ticket = self.rng.random_range(0..total);
        for (index, partner) in self.partners.iter().enumerate() {
            if ticket < partner.weight {
                return Some(index);
            }
            ticket -= partner.weight;
        }
        Some(0)
    }

    fn sample_term(&mut self) -> i32 {
        match self.rng.random_range(0..100) {
            0..8 => 6,
            8..16 => 36,
            _ => 12,
        }
    }

    fn effective_term(&mut self, original: i32, prepaid: bool) -> (i32, bool) {
        if prepaid || self.rng.random_range(0..100) >= 4 {
            (original, false)
        } else {
            ((original / 2).max(1), true)
        }
    }

    fn sample_stack(&mut self) -> Vec<StackItem> {
        let mut items = vec![StackItem {
            product_idx: 0,
            monthly: self.products[0].price,
            service: false,
        }];
        if self.rng.random_range(0..100) < 40 {
            items.push(StackItem {
                product_idx: 1,
                monthly: self.products[1].price,
                service: false,
            });
        }
        if self.rng.random_range(0..100) < 50 {
            items.push(StackItem {
                product_idx: 2,
                monthly: self.products[2].price,
                service: false,
            });
        }
        if self.rng.random_range(0..100) < 20 {
            items.push(StackItem {
                product_idx: 3,
                monthly: self.products[3].price,
                service: true,
            });
        }
        if self.rng.random_range(0..100) < 70 {
            let index = self.rng.random_range(6..self.products.len());
            items.push(StackItem {
                product_idx: index,
                monthly: self.products[index].price,
                service: self.products[index].service,
            });
        }
        items
    }

    fn person(&mut self) -> (String, String) {
        const GIVEN: [&str; 12] = [
            "Avery", "Jordan", "Riley", "Casey", "Quinn", "Morgan", "Taylor", "Reese", "Parker",
            "Rowan", "Skyler", "Drew",
        ];
        const FAMILY: [&str; 12] = [
            "Nguyen", "Patel", "Garcia", "Kim", "Novak", "Silva", "Cohen", "Berg", "Okoye", "Sato",
            "Rossi", "Diallo",
        ];
        let first = GIVEN[self.rng.random_range(0..GIVEN.len())].to_string();
        let last = FAMILY[self.rng.random_range(0..FAMILY.len())].to_string();
        (first, last)
    }

    fn company_name(&mut self) -> String {
        const A: [&str; 8] = [
            "North", "Blue", "Silver", "Red", "Open", "Clear", "Peak", "Urban",
        ];
        const B: [&str; 8] = [
            "line", "forge", "stack", "ware", "field", "base", "shift", "mint",
        ];
        self.n_acct += 0;
        format!(
            "{}{} {}",
            A[self.rng.random_range(0..A.len())],
            B[self.rng.random_range(0..B.len())],
            self.n_acct + 1
        )
    }

    fn new_account(
        &mut self,
        customer: bool,
        partner: Option<usize>,
        owner: Option<usize>,
        date: &str,
    ) -> Result<usize, WriteError> {
        self.n_acct += 1;
        self.n_contact += 1;
        let (first, last) = self.person();
        let industries = [
            "Software",
            "Healthcare",
            "Retail",
            "Manufacturing",
            "Financial Services",
            "Media",
            "Logistics",
        ];
        let countries = [
            "United States",
            "Canada",
            "United Kingdom",
            "Germany",
            "Australia",
        ];
        let country = if self.rng.random_range(0..100) < 70 {
            "United States"
        } else {
            countries[self.rng.random_range(0..countries.len())]
        };
        let ns_id = if customer {
            Some(format!("NS-CUS-{:06}", self.n_acct))
        } else {
            None
        };
        let name = self.company_name();
        let canonical = format!("ACC-{:06}", self.n_acct);
        let sf_id = format!("SF-ACC-{:06}", self.n_acct);
        let contact_id = format!("SF-CON-{:07}", self.n_contact);
        let industry = industries[self.rng.random_range(0..industries.len())].to_string();
        let account = Account {
            canonical,
            sf_id,
            ns_id,
            name,
            partner_idx: partner,
            contact_id,
            first,
            last,
            email: String::new(),
            industry,
            country: country.to_string(),
            owner_idx: owner,
            cam_idx: if customer { owner } else { None },
            customer,
            partner_account: false,
            created: date.to_string(),
            customer_since: if customer {
                Some(date.to_string())
            } else {
                None
            },
            versions: Vec::new(),
            has_opportunity: false,
        };
        let email = format!(
            "{}.{}@acct{}.example",
            slug(&account.first),
            slug(&account.last),
            self.n_acct
        );
        let mut account = account;
        account.email = email;
        self.accounts.push(account);
        self.subs_of.push(Vec::new());
        let account_idx = self.accounts.len() - 1;
        let snap_type = if customer { "customer" } else { "prospect" };
        let cam = if customer { owner } else { None };
        self.push_version(account_idx, date, snap_type, cam);
        Ok(account_idx)
    }

    fn push_version(
        &mut self,
        account_idx: usize,
        date: &str,
        account_type: &'static str,
        cam_idx: Option<usize>,
    ) {
        let versions = &mut self.accounts[account_idx].versions;
        if let Some(last) = versions.last_mut() {
            if last.date == date {
                if type_rank(account_type) >= type_rank(last.account_type) {
                    last.account_type = account_type;
                }
                if cam_idx.is_some() {
                    last.cam_idx = cam_idx;
                }
                return;
            }
        }
        versions.push(AccountSnap {
            date: date.to_string(),
            account_type,
            cam_idx,
        });
    }

    fn make_ns_customer(&mut self, account_idx: usize, _date: &str) -> Result<String, WriteError> {
        let id = format!("NS-CUS-{:06}", account_idx + 1);
        self.accounts[account_idx].ns_id = Some(id.clone());
        Ok(id)
    }

    fn push_contract(
        &mut self,
        account_idx: usize,
        opportunity_id: Option<String>,
        previous: Option<String>,
        start: &str,
        end: &str,
        original_term: i32,
        prepaid: bool,
        canceled: bool,
    ) -> usize {
        self.n_contract += 1;
        self.contracts.push(Contract {
            sf_id: format!("SF-CTR-{:07}", self.n_contract),
            account_idx,
            opportunity_id,
            previous,
            start: start.to_string(),
            end: end.to_string(),
            original_term,
            prepaid,
            renewed: false,
            canceled,
        });
        self.contracts.len() - 1
    }

    fn push_sub(&mut self, draft: SubDraft) {
        self.n_sub += 1;
        let account_idx = draft.account_idx;
        self.subs.push(Sub {
            sf_id: format!("SF-SUB-{:07}", self.n_sub),
            contract_idx: draft.contract_idx,
            account_idx,
            product_idx: draft.product_idx,
            monthly: draft.monthly,
            start: draft.start,
            end: draft.end,
            created: draft.created,
            predecessor: draft.predecessor,
            prepaid: draft.prepaid,
            original_term: draft.original_term,
            deferred: draft.deferred,
            unbilled: 0,
        });
        self.subs_of[account_idx].push(self.subs.len() - 1);
    }

    fn current_contract(&self, account_idx: usize, month: &str) -> Option<usize> {
        self.contracts
            .iter()
            .enumerate()
            .rev()
            .find_map(|(index, contract)| {
                if contract.account_idx == account_idx
                    && contract.start.as_str() <= month
                    && month < contract.end.as_str()
                {
                    Some(index)
                } else {
                    None
                }
            })
    }

    fn journal(
        &mut self,
        date: &str,
        source: &str,
        memo: &str,
        lines: &[JLine],
    ) -> Result<(), WriteError> {
        let debit: i64 = lines.iter().map(|line| line.debit).sum();
        let credit: i64 = lines.iter().map(|line| line.credit).sum();
        if debit == 0 && credit == 0 {
            return Ok(());
        }
        if debit != credit {
            self.unbalanced += 1;
        }
        self.journal_debit += debit;
        self.journal_credit += credit;
        self.n_entry += 1;
        let entry_id = format!("NS-JE-{:08}", self.n_entry);
        self.out.journal_entry.text(&entry_id);
        self.out.journal_entry.text(date);
        self.out.journal_entry.text(memo);
        self.out.journal_entry.text(source);
        self.out.journal_entry.end_row()?;
        for line in lines {
            if line.debit == 0 && line.credit == 0 {
                continue;
            }
            if line.gl == 2000 && line.credit > 0 {
                self.ap_credits += line.credit;
            }
            self.n_jline += 1;
            self.out
                .journal_line
                .text(format!("NS-JL-{:08}", self.n_jline));
            self.out.journal_line.text(&entry_id);
            self.out.journal_line.text(date);
            self.out.journal_line.text(format!("{}", line.gl));
            self.out.journal_line.num(line.debit);
            self.out.journal_line.num(line.credit);
            self.out.journal_line.maybe(line.department.clone());
            self.out.journal_line.maybe(line.worker.clone());
            self.out.journal_line.maybe(line.customer.clone());
            self.out.journal_line.maybe(line.campaign.clone());
            self.out.journal_line.text(memo);
            self.out.journal_line.end_row()?;
        }
        Ok(())
    }

    fn vendor_bill(
        &mut self,
        vendor_idx: usize,
        date: &str,
        lines: Vec<VLine>,
        pay_date: Option<String>,
    ) -> Result<(), WriteError> {
        let total: i64 = lines.iter().map(|line| line.amount).sum();
        if total <= 0 {
            return Ok(());
        }
        self.n_bill += 1;
        let bill_id = format!("NS-BILL-{:07}", self.n_bill);
        let vendor_id = self.vendors[vendor_idx].id.clone();
        let due = add_days(date, 30);
        self.out.vendor_bill.text(&bill_id);
        self.out.vendor_bill.text(&vendor_id);
        self.out.vendor_bill.text(date);
        self.out.vendor_bill.text(&due);
        self.out.vendor_bill.num(total);
        self.out.vendor_bill.text(
            lines
                .first()
                .map(|line| line.memo.clone())
                .unwrap_or_default(),
        );
        self.out.vendor_bill.end_row()?;
        self.bill_totals += total;
        let mut journal_lines = vec![JLine::plain(2000, 0, total)];
        for line in &lines {
            self.n_bill_line += 1;
            self.out
                .vendor_bill_line
                .text(format!("NS-BLN-{:07}", self.n_bill_line));
            self.out.vendor_bill_line.text(&bill_id);
            self.out.vendor_bill_line.text(format!("{}", line.gl));
            self.out.vendor_bill_line.num(line.amount);
            self.out.vendor_bill_line.maybe(line.customer.clone());
            self.out.vendor_bill_line.maybe(line.campaign.clone());
            self.out.vendor_bill_line.text(&line.memo);
            self.out.vendor_bill_line.end_row()?;
            let mut entry = JLine::plain(line.gl, line.amount, 0);
            entry.customer.clone_from(&line.customer);
            entry.campaign.clone_from(&line.campaign);
            journal_lines.push(entry);
        }
        self.journal(date, "vendor_bill", "Vendor bill", &journal_lines)?;
        if let Some(pay_date) = pay_date {
            self.journal(
                &pay_date,
                "vendor_payment",
                "Vendor payment",
                &[JLine::plain(2000, total, 0), JLine::plain(1000, 0, total)],
            )?;
        }
        Ok(())
    }

    fn write_inquiry(
        &mut self,
        id: &str,
        date: &str,
        visitor: &str,
        session: &str,
        contact: Option<&str>,
        campaign: Option<&str>,
        partner: Option<String>,
        channel: &str,
        person: Option<String>,
        email: Option<String>,
    ) -> Result<(), WriteError> {
        self.out.inquiry.text(id);
        self.out.inquiry.text(date);
        self.out.inquiry.text(visitor);
        self.out.inquiry.text(session);
        self.out.inquiry.maybe(contact.map(str::to_string));
        self.out.inquiry.maybe(campaign.map(str::to_string));
        self.out.inquiry.maybe(partner);
        self.out.inquiry.text(channel);
        self.out.inquiry.maybe(person);
        self.out.inquiry.maybe(email);
        self.out.inquiry.end_row()
    }

    fn opportunity(
        &mut self,
        account_idx: usize,
        kind: &str,
        won: bool,
        amount: i64,
        close: &str,
        owner: usize,
        sourced_by: usize,
        partner: Option<usize>,
        lost: Option<(i32, &'static str)>,
    ) -> Result<String, WriteError> {
        let reached = if won {
            6
        } else {
            lost.map(|(stage, _)| stage).unwrap_or(3)
        };
        let mut stages: Vec<i32> = (1..=reached).collect();
        if !won {
            stages.push(7);
        }
        let born = self.accounts[account_idx].created.clone();
        let earliest = sub_days(close, 25);
        let mut start = if born.as_str() > earliest.as_str() {
            born
        } else {
            earliest
        };
        if start.as_str() > close {
            start = close.to_string();
        }
        let dates = spaced_dates(&start, close, stages.len());
        let history: Vec<(i32, String)> = stages.into_iter().zip(dates).collect();
        let stage = if won { 6 } else { 7 };
        self.write_opportunity(
            account_idx,
            kind,
            stage,
            amount,
            close,
            owner,
            sourced_by,
            partner,
            lost.map(|(_, reason)| reason),
            &history,
        )
    }

    /// Prospects from the last three months that never became an opportunity.
    /// Selection is `account_idx % 17`, with no new random draws.
    fn seed_open_pipeline(&mut self, as_of: &str) -> Result<(), WriteError> {
        let window_start = month_start(self.months.saturating_sub(3));
        let sdrs = self.pool("sdr", as_of);
        if sdrs.is_empty() {
            return Ok(());
        }
        let candidates: Vec<usize> = self
            .accounts
            .iter()
            .enumerate()
            .filter(|(index, account)| {
                !account.customer
                    && !account.partner_account
                    && !account.has_opportunity
                    && account.created.as_str() >= window_start.as_str()
                    && account.created.as_str() <= as_of
                    && index % 17 == 0
            })
            .map(|(index, _)| index)
            .collect();
        for account_idx in candidates {
            let stage = i32::try_from(account_idx % 5).unwrap_or(0) + 1;
            let amount = 120_000 + (account_idx as i64 % 70) * 12_000;
            let months_ahead = i32::try_from(account_idx % 3).unwrap_or(0) + 1;
            let expected = format!("{}-15", &add_months(as_of, months_ahead)[0..7]);
            let owner = sdrs[account_idx % sdrs.len()];
            let born = self.accounts[account_idx].created.clone();
            let stages: Vec<i32> = (1..=stage).collect();
            let dates = spaced_dates(&born, as_of, stages.len());
            let history: Vec<(i32, String)> = stages.into_iter().zip(dates).collect();
            self.write_opportunity(
                account_idx,
                "New",
                stage,
                amount,
                &expected,
                owner,
                owner,
                None,
                None,
                &history,
            )?;
        }
        Ok(())
    }

    fn write_opportunity(
        &mut self,
        account_idx: usize,
        kind: &str,
        stage: i32,
        amount: i64,
        close: &str,
        owner: usize,
        sourced_by: usize,
        partner: Option<usize>,
        lost_reason: Option<&str>,
        history: &[(i32, String)],
    ) -> Result<String, WriteError> {
        self.n_opp += 1;
        self.accounts[account_idx].has_opportunity = true;
        let opp_id = format!("SF-OPP-{:07}", self.n_opp);
        let account = self.accounts[account_idx].sf_id.clone();
        let name = format!("{} - {kind}", self.accounts[account_idx].name);
        let created = history
            .first()
            .map(|(_, date)| date.clone())
            .unwrap_or_else(|| close.to_string());
        let partner_id = partner.map(|index| self.partners[index].id.clone());
        let partner_account = partner.map(|index| {
            self.accounts[self.partners[index].account_idx]
                .sf_id
                .clone()
        });
        self.out.opportunity.text(&opp_id);
        self.out.opportunity.text(account);
        self.out.opportunity.text(name);
        self.out.opportunity.text(stage_name(stage));
        self.out.opportunity.num(i64::from(stage));
        self.out.opportunity.text(kind);
        self.out.opportunity.num(amount);
        self.out.opportunity.num(stage_probability(stage));
        self.out.opportunity.text(forecast_category(stage));
        self.out.opportunity.text(&created);
        self.out.opportunity.text(close);
        self.out.opportunity.text(self.sf_user(owner));
        self.out.opportunity.text(self.sf_user(sourced_by));
        self.out.opportunity.maybe(partner_id);
        self.out.opportunity.maybe(partner_account);
        self.out.opportunity.maybe(lost_reason.map(str::to_string));
        self.out.opportunity.end_row()?;
        for (stage, date) in history {
            self.history(&opp_id, *stage, date)?;
        }
        Ok(opp_id)
    }

    fn write_lines(&mut self, opp_id: &str, lines: &[QuotedLine]) -> Result<(), WriteError> {
        for line in lines {
            self.n_opp_line += 1;
            let amount = line.monthly * i64::from(line.term_months);
            let product = self.products[line.product_idx].sf_id.clone();
            self.out
                .opportunity_line
                .text(format!("SF-LIN-{:08}", self.n_opp_line));
            self.out.opportunity_line.text(opp_id);
            self.out.opportunity_line.text(product);
            self.out.opportunity_line.num(1);
            self.out.opportunity_line.num(line.monthly);
            self.out.opportunity_line.num(i64::from(line.term_months));
            self.out.opportunity_line.num(amount);
            self.out.opportunity_line.end_row()?;
        }
        Ok(())
    }

    fn history(&mut self, opp_id: &str, stage: i32, date: &str) -> Result<(), WriteError> {
        self.n_hist += 1;
        let name = stage_name(stage);
        self.out.history.text(format!("SF-HST-{:08}", self.n_hist));
        self.out.history.text(opp_id);
        self.out.history.text(name);
        self.out.history.num(i64::from(stage));
        self.out.history.text(date);
        self.out.history.end_row()
    }

    fn book_and_pay(
        &mut self,
        opp_id: &str,
        contract_idx: usize,
        account_idx: usize,
        owner: usize,
        kind: &str,
        tcv: i64,
        arr: i64,
        date: &str,
        partner: Option<usize>,
    ) -> Result<(), WriteError> {
        self.n_book += 1;
        let booking_id = format!("SF-BKG-{:07}", self.n_book);
        let contract_id = self.contracts[contract_idx].sf_id.clone();
        let account_sf = self.accounts[account_idx].sf_id.clone();
        let canonical = self.accounts[account_idx].canonical.clone();
        let ns = self.accounts[account_idx].ns_id.clone();
        self.out.booking.text(&booking_id);
        self.out.booking.text(opp_id);
        self.out.booking.text(contract_id);
        self.out.booking.text(account_sf);
        self.out.booking.text(self.sf_user(owner));
        self.out.booking.text(date);
        self.out.booking.text(kind);
        self.out.booking.num(tcv);
        self.out.booking.num(arr);
        self.out.booking.end_row()?;
        self.bookings += 1;
        self.out.cross_revenue.text(canonical);
        self.out.cross_revenue.text(opp_id);
        self.out.cross_revenue.text(&booking_id);
        self.out.cross_revenue.maybe(ns);
        self.out.cross_revenue.end_row()?;

        let Some(rate) = commission_rate(kind) else {
            self.commission_errors += 1;
            return Ok(());
        };
        let mut credits = vec![(owner, "primary", 100i64, arr)];
        if kind == "New" {
            if let Some(partner_idx) = partner {
                let overlay = arr * 20 / 100;
                credits = vec![
                    (owner, "primary", 80, arr - overlay),
                    (
                        self.partners[partner_idx].pam_idx,
                        "partner_overlay",
                        20,
                        overlay,
                    ),
                ];
            }
        }
        let pct: i64 = credits.iter().map(|(_, _, pct, _)| *pct).sum();
        let credited: i64 = credits.iter().map(|(_, _, _, amount)| *amount).sum();
        if pct != 100 || credited != arr {
            self.quota_errors += 1;
        }
        let last = month_end(self.months - 1);
        let pay_on = format!("{}-15", &add_months(&month_of(date), 1)[0..7]);
        let paid = pay_on.as_str() <= last.as_str();
        for (worker, role, pct, arr_credit) in credits {
            self.n_credit += 1;
            let credit_id = format!("SF-QCR-{:07}", self.n_credit);
            let user = self.sf_user(worker);
            self.out.quota.text(&credit_id);
            self.out.quota.text(&booking_id);
            self.out.quota.text(&user);
            self.out.quota.text(role);
            self.out.quota.num(pct);
            self.out.quota.num(arr_credit);
            self.out.quota.end_row()?;
            let amount = arr_credit * rate / 100;
            let expected = arr_credit * commission_rate(kind).unwrap_or(0) / 100;
            if amount != expected {
                self.commission_errors += 1;
            }
            self.n_earn += 1;
            self.out.earning.text(format!("SF-ERN-{:07}", self.n_earn));
            self.out.earning.text(&credit_id);
            self.out.earning.text(&booking_id);
            self.out.earning.text(user);
            self.out.earning.text(date);
            self.out.earning.text(kind);
            self.out.earning.num(rate);
            self.out.earning.num(amount);
            self.out.earning.text(if paid && amount > 0 {
                "Paid"
            } else {
                "Accrued"
            });
            self.out.earning.end_row()?;
            if amount > 0 {
                let emp = self.ns_emp(worker);
                self.journal(
                    date,
                    "commission",
                    "Sales commission accrual",
                    &[
                        JLine {
                            worker: Some(emp.clone()),
                            ..JLine::plain(6100, amount, 0)
                        },
                        JLine {
                            worker: Some(emp),
                            ..JLine::plain(2300, 0, amount)
                        },
                    ],
                )?;
                if paid {
                    self.journal(
                        &pay_on,
                        "commission_payment",
                        "Sales commission payment",
                        &[JLine::plain(2300, amount, 0), JLine::plain(1000, 0, amount)],
                    )?;
                }
            }
        }
        Ok(())
    }

    fn open_web(&self, month_index: usize) -> Result<TableOut, WriteError> {
        let start = month_start(month_index);
        let path = format!(
            "raw/web/event/year={}/month={}/part-000.parquet",
            &start[0..4],
            &start[5..7]
        );
        TableOut::open(Path::new(&self.dir_note), &path, WEB_COLS)
    }

    fn event(
        &mut self,
        web: &mut TableOut,
        date: &str,
        event_type: &str,
        visitor: &str,
        session: &str,
        page: &str,
        campaign: Option<&str>,
        inquiry: Option<&str>,
        contact: Option<&str>,
    ) -> Result<(), WriteError> {
        self.n_event += 1;
        let hour = self.n_event % 24;
        web.text(format!("WEB-EVT-{:010}", self.n_event));
        web.text(format!("{date}T{hour:02}:00:00Z"));
        web.text(event_type);
        web.text(visitor);
        web.text(session);
        web.text(page);
        web.maybe(campaign.map(str::to_string));
        web.maybe(inquiry.map(str::to_string));
        web.maybe(contact.map(str::to_string));
        web.end_row()
    }

    fn browse_events(
        &mut self,
        web: &mut TableOut,
        date: &str,
        visitor: &str,
        session: &str,
        campaign: Option<&str>,
        inquiry: Option<&str>,
        contact: Option<&str>,
    ) -> Result<(), WriteError> {
        for page in 0..4 {
            self.event(
                web,
                date,
                "pageview",
                visitor,
                session,
                PAGES[page % PAGES.len()],
                campaign,
                inquiry,
                contact,
            )?;
        }
        for _ in 0..2 {
            self.event(
                web, date, "click", visitor, session, "/pricing", campaign, inquiry, contact,
            )?;
        }
        Ok(())
    }

    fn chat_events(
        &mut self,
        web: &mut TableOut,
        date: &str,
        visitor: &str,
        session: &str,
        campaign: Option<&str>,
        inquiry: Option<&str>,
        contact: Option<&str>,
    ) -> Result<(), WriteError> {
        self.event(
            web,
            date,
            "chatbot_start",
            visitor,
            session,
            "/demo",
            campaign,
            inquiry,
            contact,
        )?;
        for _ in 0..3 {
            self.event(
                web,
                date,
                "chatbot_turn",
                visitor,
                session,
                "/demo",
                campaign,
                inquiry,
                contact,
            )?;
        }
        self.event(
            web, date, "identify", visitor, session, "/demo", campaign, inquiry, contact,
        )?;
        Ok(())
    }

    fn visitor(&mut self) -> String {
        if !self.recent_visitors.is_empty() && self.rng.random_range(0..100) < 30 {
            let index = self.rng.random_range(0..self.recent_visitors.len());
            return self.recent_visitors[index].clone();
        }
        self.n_visitor += 1;
        let id = format!("WEB-VIS-{:08}", self.n_visitor);
        self.recent_visitors.push_back(id.clone());
        if self.recent_visitors.len() > 2_000 {
            self.recent_visitors.pop_front();
        }
        id
    }

    fn pick_campaign(&mut self, date: &str) -> Option<usize> {
        if self.rng.random_range(0..100) < 15 {
            return None;
        }
        let active: Vec<usize> = self
            .campaigns
            .iter()
            .enumerate()
            .filter(|(_, campaign)| campaign.start.as_str() <= date && date < campaign.end.as_str())
            .map(|(index, _)| index)
            .collect();
        if active.is_empty() {
            None
        } else {
            Some(active[self.rng.random_range(0..active.len())])
        }
    }

    fn finish(mut self, dir: &Path) -> Result<HarborlineReport, WriteError> {
        if self.payslip_gross != self.wage_debits || self.payslip_benefits != self.benefit_debits {
            self.payroll_errors += 1;
        }
        if self.bill_totals != self.ap_credits {
            self.partner_fee_errors += 1;
        }
        let as_of = month_end(self.months - 1);
        self.seed_open_pipeline(&as_of)?;
        let last_month = month_start(self.months - 1);
        for worker in &self.workers {
            let status = person_status(&worker.term, &as_of);
            self.out.worker.text(&worker.id);
            self.out.worker.text(&worker.first);
            self.out.worker.text(&worker.last);
            self.out.worker.text(&worker.email);
            self.out.worker.text(&worker.department);
            self.out.worker.text(&worker.title);
            self.out.worker.text(&worker.role);
            self.out.worker.text(&worker.hire);
            self.out.worker.maybe(worker.term.clone());
            self.out.worker.text(status);
            self.out.worker.maybe(worker.manager.clone());
            self.out.worker.num(worker.base_annual);
            self.out.worker.end_row()?;
            if let Some(user_id) = &worker.sf_user {
                self.out.user.text(user_id);
                self.out.user.text(&worker.id);
                self.out.user.text(&worker.first);
                self.out.user.text(&worker.last);
                self.out.user.text(&worker.email);
                self.out.user.text(&worker.title);
                self.out.user.text(status);
                self.out.user.end_row()?;
            }
        }
        let mut live = vec![false; self.accounts.len()];
        for sub in &self.subs {
            if sub.start.as_str() <= last_month.as_str() && last_month.as_str() < sub.end.as_str() {
                live[sub.account_idx] = true;
            }
        }
        let account_count = self.accounts.len();
        for account_idx in 0..account_count {
            if !(self.accounts[account_idx].customer && !live[account_idx]) {
                continue;
            }
            let Some(date) = self.subs_of[account_idx]
                .iter()
                .map(|&sub_idx| self.subs[sub_idx].end.clone())
                .max()
            else {
                continue;
            };
            let cam = self.accounts[account_idx].cam_idx;
            self.push_version(account_idx, &date, "churned_customer", cam);
        }
        let mut vendor_of_account = vec![None; account_count];
        for partner in &self.partners {
            vendor_of_account[partner.account_idx] =
                Some(self.vendors[partner.vendor_idx].id.clone());
        }
        for (account_idx, account) in self.accounts.iter().enumerate() {
            let account_type = if account.partner_account {
                "partner"
            } else if account.customer && live[account_idx] {
                "customer"
            } else if account.customer {
                "churned_customer"
            } else {
                "prospect"
            };
            let contact_type = match account_type {
                "partner" => "contact",
                "prospect" => "lead",
                "customer" => "customer",
                _ => "churned_customer",
            };
            let scrub = identity_removed(account_type == "churned_customer", account_idx);
            let name = if scrub {
                "DELETED".to_string()
            } else {
                account.name.clone()
            };
            let first = if scrub {
                "DELETED".to_string()
            } else {
                account.first.clone()
            };
            let last = if scrub {
                "DELETED".to_string()
            } else {
                account.last.clone()
            };
            let email = if scrub {
                "DELETED".to_string()
            } else {
                account.email.clone()
            };
            let partner_account = account.partner_idx.map(|index| {
                self.accounts[self.partners[index].account_idx]
                    .sf_id
                    .clone()
            });
            let partner_vendor = account
                .partner_idx
                .map(|index| self.partners[index].id.clone());
            let title = if account.partner_account {
                "Partner Manager"
            } else {
                "Buyer"
            };
            for snap in ordered_versions(&account.versions) {
                let cam_user = snap
                    .cam_idx
                    .and_then(|index| self.workers[index].sf_user.clone());
                let ns_customer = match snap.account_type {
                    "customer" | "churned_customer" => account.ns_id.clone(),
                    _ => None,
                };
                let ns_vendor = if snap.account_type == "partner" {
                    vendor_of_account[account_idx].clone()
                } else {
                    None
                };
                self.out.account.text(&account.sf_id);
                self.out.account.text(&name);
                self.out.account.text(&account.industry);
                self.out.account.text(snap.account_type);
                self.out.account.text(&account.country);
                self.out.account.text(&snap.date);
                self.out.account.text(&account.contact_id);
                self.out.account.maybe(cam_user);
                self.out.account.maybe(partner_account.clone());
                self.out.account.maybe(ns_customer);
                self.out.account.maybe(ns_vendor);
                self.out.account.end_row()?;
            }
            self.out.contact.text(&account.contact_id);
            self.out.contact.text(&account.sf_id);
            self.out.contact.text(&first);
            self.out.contact.text(&last);
            self.out.contact.text(&email);
            self.out.contact.text(title);
            self.out.contact.text(contact_type);
            self.out.contact.text("true");
            self.out.contact.end_row()?;
            if account.customer && account_idx % 3 == 0 {
                self.n_contact += 1;
                let contact_id = format!("SF-CON-{:07}", self.n_contact);
                let extra_email = if scrub {
                    "DELETED".to_string()
                } else {
                    format!("ops.{contact_id}@acct{account_idx}.example")
                };
                let extra_first = if scrub { "DELETED" } else { "Robin" };
                let extra_last = if scrub { "DELETED" } else { "Blake" };
                self.out.contact.text(&contact_id);
                self.out.contact.text(&account.sf_id);
                self.out.contact.text(extra_first);
                self.out.contact.text(extra_last);
                self.out.contact.text(&extra_email);
                self.out.contact.text("Operations");
                self.out.contact.text("contact");
                self.out.contact.text("false");
                self.out.contact.end_row()?;
            }
            self.out.cross_account.text(&account.canonical);
            self.out.cross_account.text(&account.sf_id);
            self.out.cross_account.maybe(account.ns_id.clone());
            self.out.cross_account.maybe(partner_vendor);
            self.out.cross_account.end_row()?;
            if let Some(ns_id) = &account.ns_id {
                let opened = account
                    .customer_since
                    .clone()
                    .unwrap_or_else(|| account.created.clone());
                let ns_status = if live[account_idx] {
                    "active"
                } else {
                    "deactivated"
                };
                self.out.customer.text(ns_id);
                self.out.customer.text(&name);
                self.out.customer.text(&email);
                self.out.customer.text(&account.country);
                self.out.customer.text(&opened);
                self.out.customer.maybe(
                    account
                        .partner_idx
                        .map(|index| self.partners[index].id.clone()),
                );
                self.out.customer.text(&account.sf_id);
                self.out.customer.text(ns_status);
                self.out.customer.end_row()?;
            }
        }
        for campaign in &self.campaigns {
            self.out.campaign.text(&campaign.id);
            self.out.campaign.text(&campaign.name);
            self.out.campaign.text(&campaign.channel);
            self.out.campaign.text(&campaign.owner_sf);
            self.out.campaign.text(&campaign.start);
            self.out.campaign.text(&campaign.end);
            self.out.campaign.maybe(campaign.partner_id.clone());
            self.out.campaign.end_row()?;
        }
        for contract in &self.contracts {
            let account = self.accounts[contract.account_idx].sf_id.clone();
            let status = life_status(
                &contract.end,
                &last_month,
                contract.renewed,
                contract.canceled,
            );
            self.out.contract.text(&contract.sf_id);
            self.out.contract.text(account);
            self.out.contract.maybe(contract.opportunity_id.clone());
            self.out.contract.maybe(contract.previous.clone());
            self.out.contract.text(&contract.start);
            self.out.contract.text(&contract.end);
            self.out.contract.num(i64::from(contract.original_term));
            self.out.contract.text(status);
            self.out.contract.text(if contract.prepaid {
                "Annual Prepay"
            } else {
                "Monthly"
            });
            self.out.contract.end_row()?;
        }
        for sub in &self.subs {
            let contract = &self.contracts[sub.contract_idx];
            let renewed = contract.renewed && sub.end == contract.end;
            let canceled = contract.canceled && sub.end == contract.end;
            let status = life_status(&sub.end, &last_month, renewed, canceled);
            let account = self.accounts[sub.account_idx].sf_id.clone();
            let contract_id = contract.sf_id.clone();
            let product = self.products[sub.product_idx].sf_id.clone();
            let predecessor = sub.predecessor.clone();
            let sub_id = sub.sf_id.clone();
            let start = sub.start.clone();
            let end = sub.end.clone();
            let created = sub.created.clone();
            let monthly = sub.monthly;
            self.out.subscription.text(sub_id);
            self.out.subscription.text(contract_id);
            self.out.subscription.text(account);
            self.out.subscription.text(product);
            self.out.subscription.num(1);
            self.out.subscription.num(monthly);
            self.out.subscription.text(start);
            self.out.subscription.text(end);
            self.out.subscription.text(created);
            self.out.subscription.text(status);
            self.out.subscription.maybe(predecessor);
            self.out.subscription.end_row()?;
        }
        for product in &self.products {
            self.out.product.text(&product.sf_id);
            self.out.product.text(&product.name);
            self.out.product.text(&product.family);
            self.out
                .product
                .text(if product.flagship { "true" } else { "false" });
            self.out
                .product
                .text(if product.service { "true" } else { "false" });
            self.out.product.num(product.price);
            self.out.product.text(&product.ns_id);
            self.out.product.end_row()?;
            self.out.item.text(&product.ns_id);
            self.out.item.text(&product.name);
            self.out.item.text(&product.family);
            self.out.item.text(format!("{}", product.gl));
            self.out.item.end_row()?;
            self.out.cross_product.text(&product.sf_id);
            self.out.cross_product.text(&product.ns_id);
            self.out.cross_product.text(&product.name);
            self.out.cross_product.end_row()?;
        }
        for vendor in &self.vendors {
            let external_id = vendor.partner_id.as_ref().and_then(|partner_id| {
                self.partners
                    .iter()
                    .find(|partner| partner.id == *partner_id)
                    .map(|partner| self.accounts[partner.account_idx].sf_id.clone())
            });
            self.out.vendor.text(&vendor.id);
            self.out.vendor.text(&vendor.name);
            self.out.vendor.text(&vendor.category);
            self.out.vendor.maybe(vendor.partner_id.clone());
            self.out.vendor.maybe(external_id);
            self.out.vendor.text("active");
            self.out.vendor.end_row()?;
        }
        for (number, name, kind) in GL_ACCOUNTS {
            self.out.gl_account.text(*number);
            self.out.gl_account.text(*number);
            self.out.gl_account.text(*name);
            self.out.gl_account.text(*kind);
            self.out.gl_account.end_row()?;
        }
        for worker in &self.workers {
            self.out.cross_employee.text(&worker.canonical);
            self.out.cross_employee.text(&worker.id);
            self.out.cross_employee.maybe(worker.sf_user.clone());
            self.out.cross_employee.text(&worker.ns_emp);
            self.out.cross_employee.end_row()?;
        }
        let ending_employees = self
            .workers
            .iter()
            .filter(|worker| employed(worker, &as_of))
            .count() as u32;
        let active_customers_end = self.active_logos(&last_month);
        let summary = HarborlineSummary {
            months: self.months as u16,
            volume_divisor: self.divisor,
            opening_customers: self.opening_customers,
            active_customers_end,
            ending_employees,
            journal_debit_cents: self.journal_debit,
            journal_credit_cents: self.journal_credit,
            unbalanced_entries: self.unbalanced,
            quota_errors: self.quota_errors,
            commission_errors: self.commission_errors,
            partner_fee_errors: self.partner_fee_errors,
            payroll_errors: self.payroll_errors,
            deferred_errors: self.deferred_errors,
            web_events: self.web_events,
            bookings: self.bookings,
            invoices: self.invoices,
            payslips: self.payslips,
            cases: self.cases,
        };
        let mut tables = Vec::new();
        let out = self.out;
        for finished in [
            out.worker.finish()?,
            out.payslip.finish()?,
            out.user.finish()?,
            out.account.finish()?,
            out.contact.finish()?,
            out.campaign.finish()?,
            out.inquiry.finish()?,
            out.opportunity.finish()?,
            out.history.finish()?,
            out.opportunity_line.finish()?,
            out.booking.finish()?,
            out.quota.finish()?,
            out.earning.finish()?,
            out.contract.finish()?,
            out.subscription.finish()?,
            out.product.finish()?,
            out.case.finish()?,
            out.customer.finish()?,
            out.item.finish()?,
            out.invoice.finish()?,
            out.invoice_line.finish()?,
            out.payment.finish()?,
            out.credit_memo.finish()?,
            out.vendor.finish()?,
            out.vendor_bill.finish()?,
            out.vendor_bill_line.finish()?,
            out.gl_account.finish()?,
            out.journal_entry.finish()?,
            out.journal_line.finish()?,
            out.cross_account.finish()?,
            out.cross_employee.finish()?,
            out.cross_product.finish()?,
            out.cross_revenue.finish()?,
        ] {
            tables.push(WrittenTable {
                relative_path: finished.0,
                rows: finished.1,
            });
        }
        tables.extend(self.tables);
        write_profile(dir, self.seed, self.months, self.divisor, &as_of)?;
        write_summary(dir, &summary)?;
        write_catalog(dir)?;
        fs::create_dir_all(dir.join("raw/web/event"))?;
        Ok(HarborlineReport { tables, summary })
    }
}

const WEB_COLS: &[(&str, bool)] = &[
    ("event_id", true),
    ("event_time", true),
    ("event_type", true),
    ("visitor_id", true),
    ("session_id", true),
    ("page", true),
    ("campaign_id", true),
    ("inquiry_id", true),
    ("contact_id", true),
];

const GL_ACCOUNTS: &[(&str, &str, &str)] = &[
    ("1000", "Cash", "Asset"),
    ("1200", "Accounts Receivable", "Asset"),
    ("1300", "Unbilled Receivables", "Asset"),
    ("2000", "Accounts Payable", "Liability"),
    ("2300", "Accrued Commissions", "Liability"),
    ("2400", "Deferred Revenue", "Liability"),
    ("3200", "Retained Earnings", "Equity"),
    ("4000", "Subscription Revenue", "Revenue"),
    ("4100", "Services Revenue", "Revenue"),
    ("4200", "Revenue Contra", "Revenue"),
    ("5000", "Partner Referral Fees", "Expense"),
    ("5100", "Hosting", "Expense"),
    ("6100", "Sales Commission Expense", "Expense"),
    ("6200", "Wages", "Expense"),
    ("6300", "Benefits", "Expense"),
    ("6400", "Marketing Programs", "Expense"),
    ("6500", "Software", "Expense"),
    ("6600", "Facilities", "Expense"),
    ("6700", "Professional Services", "Expense"),
    ("6800", "Travel", "Expense"),
];

fn text(name: &str) -> (&str, bool) {
    (name, true)
}

fn num(name: &str) -> (&str, bool) {
    (name, false)
}

impl Outputs {
    fn open(dir: &Path) -> Result<Self, WriteError> {
        Ok(Self {
            worker: TableOut::open(
                dir,
                "raw/workday/worker.parquet",
                &[
                    text("worker_id"),
                    text("first_name"),
                    text("last_name"),
                    text("email"),
                    text("department"),
                    text("title"),
                    text("role"),
                    text("hire_date"),
                    text("termination_date"),
                    text("status"),
                    text("manager_worker_id"),
                    num("annual_base_cents"),
                ],
            )?,
            payslip: TableOut::open(
                dir,
                "raw/workday/payslip.parquet",
                &[
                    text("payslip_id"),
                    text("worker_id"),
                    text("pay_date"),
                    num("gross_cents"),
                    num("benefits_cents"),
                ],
            )?,
            user: TableOut::open(
                dir,
                "raw/salesforce/user.parquet",
                &[
                    text("user_id"),
                    text("worker_id"),
                    text("first_name"),
                    text("last_name"),
                    text("email"),
                    text("title"),
                    text("status"),
                ],
            )?,
            account: TableOut::open(
                dir,
                "raw/salesforce/account.parquet",
                &[
                    text("account_id"),
                    text("name"),
                    text("industry"),
                    text("account_type"),
                    text("billing_country"),
                    text("created_date"),
                    text("primary_contact_id"),
                    text("cam_user_id"),
                    text("partner_account_id"),
                    text("netsuite_customer_id"),
                    text("netsuite_vendor_id"),
                ],
            )?,
            contact: TableOut::open(
                dir,
                "raw/salesforce/contact.parquet",
                &[
                    text("contact_id"),
                    text("account_id"),
                    text("first_name"),
                    text("last_name"),
                    text("email"),
                    text("title"),
                    text("contact_type"),
                    text("is_primary"),
                ],
            )?,
            campaign: TableOut::open(
                dir,
                "raw/salesforce/campaign.parquet",
                &[
                    text("campaign_id"),
                    text("name"),
                    text("channel"),
                    text("owner_user_id"),
                    text("start_date"),
                    text("end_date"),
                    text("partner_id"),
                ],
            )?,
            inquiry: TableOut::open(
                dir,
                "raw/salesforce/inquiry.parquet",
                &[
                    text("inquiry_id"),
                    text("created_date"),
                    text("visitor_id"),
                    text("session_id"),
                    text("contact_id"),
                    text("campaign_id"),
                    text("partner_id"),
                    text("channel"),
                    text("person_name"),
                    text("email"),
                ],
            )?,
            opportunity: TableOut::open(
                dir,
                "raw/salesforce/opportunity.parquet",
                &[
                    text("opportunity_id"),
                    text("account_id"),
                    text("name"),
                    text("stage_name"),
                    num("stage_number"),
                    text("opportunity_type"),
                    num("amount_cents"),
                    num("probability_percent"),
                    text("forecast_category"),
                    text("created_date"),
                    text("close_date"),
                    text("owner_user_id"),
                    text("sourced_by_user_id"),
                    text("partner_id"),
                    text("partner_account_id"),
                    text("lost_reason"),
                ],
            )?,
            history: TableOut::open(
                dir,
                "raw/salesforce/opportunity_history.parquet",
                &[
                    text("history_id"),
                    text("opportunity_id"),
                    text("stage_name"),
                    num("stage_number"),
                    text("entered_date"),
                ],
            )?,
            opportunity_line: TableOut::open(
                dir,
                "raw/salesforce/opportunity_line.parquet",
                &[
                    text("line_id"),
                    text("opportunity_id"),
                    text("product_id"),
                    num("quantity"),
                    num("monthly_price_cents"),
                    num("term_months"),
                    num("amount_cents"),
                ],
            )?,
            booking: TableOut::open(
                dir,
                "raw/salesforce/booking.parquet",
                &[
                    text("booking_id"),
                    text("opportunity_id"),
                    text("contract_id"),
                    text("account_id"),
                    text("owner_user_id"),
                    text("booking_date"),
                    text("booking_type"),
                    num("tcv_cents"),
                    num("arr_cents"),
                ],
            )?,
            quota: TableOut::open(
                dir,
                "raw/salesforce/quota_credit.parquet",
                &[
                    text("quota_credit_id"),
                    text("booking_id"),
                    text("user_id"),
                    text("credit_role"),
                    num("credit_percent"),
                    num("arr_credit_cents"),
                ],
            )?,
            earning: TableOut::open(
                dir,
                "raw/salesforce/commission_earning.parquet",
                &[
                    text("earning_id"),
                    text("quota_credit_id"),
                    text("booking_id"),
                    text("user_id"),
                    text("earned_date"),
                    text("booking_type"),
                    num("rate_percent"),
                    num("amount_cents"),
                    text("status"),
                ],
            )?,
            contract: TableOut::open(
                dir,
                "raw/salesforce/contract.parquet",
                &[
                    text("contract_id"),
                    text("account_id"),
                    text("opportunity_id"),
                    text("previous_contract_id"),
                    text("start_date"),
                    text("end_date"),
                    num("term_months"),
                    text("status"),
                    text("billing_frequency"),
                ],
            )?,
            subscription: TableOut::open(
                dir,
                "raw/salesforce/subscription.parquet",
                &[
                    text("subscription_id"),
                    text("contract_id"),
                    text("account_id"),
                    text("product_id"),
                    num("quantity"),
                    num("monthly_price_cents"),
                    text("start_date"),
                    text("end_date"),
                    text("created_date"),
                    text("status"),
                    text("predecessor_subscription_id"),
                ],
            )?,
            product: TableOut::open(
                dir,
                "raw/salesforce/product.parquet",
                &[
                    text("product_id"),
                    text("name"),
                    text("family"),
                    text("is_flagship"),
                    text("is_service"),
                    num("list_price_cents"),
                    text("netsuite_item_id"),
                ],
            )?,
            case: TableOut::open(
                dir,
                "raw/salesforce/case.parquet",
                &[
                    text("case_id"),
                    text("account_id"),
                    text("contact_id"),
                    text("owner_user_id"),
                    text("opened_date"),
                    text("closed_date"),
                    text("status"),
                    text("subject"),
                ],
            )?,
            customer: TableOut::open(
                dir,
                "raw/netsuite/customer.parquet",
                &[
                    text("customer_id"),
                    text("entity_id"),
                    text("email"),
                    text("country"),
                    text("created_date"),
                    text("partner_id"),
                    text("external_id"),
                    text("status"),
                ],
            )?,
            item: TableOut::open(
                dir,
                "raw/netsuite/item.parquet",
                &[
                    text("item_id"),
                    text("item_name"),
                    text("family"),
                    text("income_account"),
                ],
            )?,
            invoice: TableOut::open(
                dir,
                "raw/netsuite/invoice.parquet",
                &[
                    text("invoice_id"),
                    text("customer_id"),
                    text("tran_date"),
                    text("due_date"),
                    text("status"),
                    num("total_cents"),
                ],
            )?,
            invoice_line: TableOut::open(
                dir,
                "raw/netsuite/invoice_line.parquet",
                &[
                    text("line_id"),
                    text("invoice_id"),
                    text("item_id"),
                    text("subscription_id"),
                    num("amount_cents"),
                    text("period_start"),
                    text("period_end"),
                ],
            )?,
            payment: TableOut::open(
                dir,
                "raw/netsuite/payment.parquet",
                &[
                    text("payment_id"),
                    text("customer_id"),
                    text("invoice_id"),
                    text("tran_date"),
                    num("amount_cents"),
                ],
            )?,
            credit_memo: TableOut::open(
                dir,
                "raw/netsuite/credit_memo.parquet",
                &[
                    text("credit_memo_id"),
                    text("customer_id"),
                    text("invoice_id"),
                    text("tran_date"),
                    num("amount_cents"),
                ],
            )?,
            vendor: TableOut::open(
                dir,
                "raw/netsuite/vendor.parquet",
                &[
                    text("vendor_id"),
                    text("name"),
                    text("category"),
                    text("partner_id"),
                    text("external_id"),
                    text("status"),
                ],
            )?,
            vendor_bill: TableOut::open(
                dir,
                "raw/netsuite/vendor_bill.parquet",
                &[
                    text("bill_id"),
                    text("vendor_id"),
                    text("tran_date"),
                    text("due_date"),
                    num("total_cents"),
                    text("memo"),
                ],
            )?,
            vendor_bill_line: TableOut::open(
                dir,
                "raw/netsuite/vendor_bill_line.parquet",
                &[
                    text("line_id"),
                    text("bill_id"),
                    text("gl_account_id"),
                    num("amount_cents"),
                    text("customer_id"),
                    text("campaign_id"),
                    text("memo"),
                ],
            )?,
            gl_account: TableOut::open(
                dir,
                "raw/netsuite/gl_account.parquet",
                &[
                    text("gl_account_id"),
                    text("account_number"),
                    text("name"),
                    text("account_type"),
                ],
            )?,
            journal_entry: TableOut::open(
                dir,
                "raw/netsuite/journal_entry.parquet",
                &[
                    text("entry_id"),
                    text("tran_date"),
                    text("memo"),
                    text("source"),
                ],
            )?,
            journal_line: TableOut::open(
                dir,
                "raw/netsuite/journal_line.parquet",
                &[
                    text("line_id"),
                    text("entry_id"),
                    text("tran_date"),
                    text("gl_account_id"),
                    num("debit_cents"),
                    num("credit_cents"),
                    text("department"),
                    text("worker_id"),
                    text("customer_id"),
                    text("campaign_id"),
                    text("memo"),
                ],
            )?,
            cross_account: TableOut::open(
                dir,
                "meta/crosswalk_account.parquet",
                &[
                    text("canonical_account_id"),
                    text("salesforce_account_id"),
                    text("netsuite_customer_id"),
                    text("partner_id"),
                ],
            )?,
            cross_employee: TableOut::open(
                dir,
                "meta/crosswalk_employee.parquet",
                &[
                    text("canonical_employee_id"),
                    text("workday_worker_id"),
                    text("salesforce_user_id"),
                    text("netsuite_employee_id"),
                ],
            )?,
            cross_product: TableOut::open(
                dir,
                "meta/crosswalk_product.parquet",
                &[
                    text("salesforce_product_id"),
                    text("netsuite_item_id"),
                    text("product_name"),
                ],
            )?,
            cross_revenue: TableOut::open(
                dir,
                "meta/crosswalk_revenue.parquet",
                &[
                    text("canonical_account_id"),
                    text("salesforce_opportunity_id"),
                    text("salesforce_booking_id"),
                    text("netsuite_customer_id"),
                ],
            )?,
        })
    }
}

fn stage_name(stage: i32) -> &'static str {
    match stage {
        1 => "Stage 1 - Qualify",
        2 => "Stage 2 - Discover",
        3 => "Stage 3 - Evaluate",
        4 => "Stage 4 - Propose",
        5 => "Stage 5 - Negotiate",
        6 => "Closed Won",
        _ => "Closed Lost",
    }
}

fn forecast_category(stage: i32) -> &'static str {
    match stage {
        1 | 2 => "Pipeline",
        3 | 4 => "Best Case",
        5 => "Commit",
        6 => "Closed",
        _ => "Omitted",
    }
}

fn stage_probability(stage: i32) -> i64 {
    match stage {
        1 => 10,
        2 => 20,
        3 => 40,
        4 => 60,
        5 => 80,
        6 => 100,
        _ => 0,
    }
}

/// `count` dates from `start` through `end`. The last date is `end` when there is room.
/// A single date stays on `start`, which is where a stage-1 deal was opened.
fn spaced_dates(start: &str, end: &str, count: usize) -> Vec<String> {
    if count == 0 {
        return Vec::new();
    }
    let end = if start > end { start } else { end };
    if count == 1 {
        return vec![start.to_string()];
    }
    let span = u32::try_from(days_between(start, end).max(0)).unwrap_or(0);
    let gaps = u32::try_from(count - 1).unwrap_or(1);
    (0..count)
        .map(|index| {
            if index + 1 == count {
                end.to_string()
            } else {
                let step = span * u32::try_from(index).unwrap_or(0) / gaps;
                add_days(start, step)
            }
        })
        .collect()
}

fn commission_rate(kind: &str) -> Option<i64> {
    match kind {
        "New" => Some(8),
        "Renewal" => Some(2),
        "Upsell" => Some(10),
        _ => None,
    }
}

fn life_status(end: &str, last_month: &str, renewed: bool, canceled: bool) -> &'static str {
    if renewed {
        "Renewed"
    } else if end > last_month {
        "Active"
    } else if canceled {
        "Canceled"
    } else {
        "Expired"
    }
}

fn sub_days(iso: &str, mut days: u32) -> String {
    let mut year: i32 = iso[0..4].parse().unwrap();
    let mut month: u32 = iso[5..7].parse().unwrap();
    let mut day: u32 = iso[8..10].parse().unwrap();
    while days > 0 {
        if day > days {
            day -= days;
            break;
        }
        days -= day;
        month -= 1;
        if month == 0 {
            month = 12;
            year -= 1;
        }
        day = days_in_month(year, month);
    }
    ymd(year, month, day)
}

fn slug(value: &str) -> String {
    value
        .chars()
        .filter(|ch| ch.is_ascii_alphanumeric())
        .flat_map(|ch| ch.to_lowercase())
        .collect()
}

fn close_date(index: usize) -> String {
    let start = month_start(index);
    format!("{}-15", &start[0..7])
}

fn product_catalog() -> Vec<Product> {
    let specs = [
        ("Relay Platform", "Relay", true, false, 32_000i64, 4000u16),
        ("Insight Analytics", "Insight", true, false, 110_000, 4000),
        ("Connect Hub", "Connect", true, false, 30_000, 4000),
        ("Implementation", "Services", false, true, 200_000, 4100),
        ("Onboarding", "Services", false, true, 80_000, 4100),
        ("Services Retainer", "Services", false, true, 50_000, 4100),
        ("Relay Seats", "Relay", false, false, 8_000, 4000),
        ("Relay SMS", "Relay", false, false, 12_000, 4000),
        ("Relay Deliverability", "Relay", false, false, 15_000, 4000),
        ("Insight Seats", "Insight", false, false, 20_000, 4000),
        ("Insight Export", "Insight", false, false, 18_000, 4000),
        ("Insight Replay", "Insight", false, false, 22_000, 4000),
        ("Insight Retention", "Insight", false, false, 9_000, 4000),
        (
            "Connect Destinations",
            "Connect",
            false,
            false,
            11_000,
            4000,
        ),
        ("Shopify Connector", "Connect", false, false, 14_000, 4000),
        ("HubSpot Connector", "Connect", false, false, 14_000, 4000),
        ("Vercel Connector", "Connect", false, false, 14_000, 4000),
        ("Connect Audit", "Connect", false, false, 7_000, 4000),
        ("SSO", "Platform", false, false, 10_000, 4000),
        ("Sandbox", "Platform", false, false, 6_000, 4000),
        ("Audit Log", "Platform", false, false, 5_000, 4000),
        ("Premium Support", "Platform", false, false, 25_000, 4000),
        ("Compliance Pack", "Platform", false, false, 16_000, 4000),
        (
            "Dedicated Environment",
            "Platform",
            false,
            false,
            40_000,
            4000,
        ),
        ("API Throughput", "Platform", false, false, 13_000, 4000),
        ("Data Residency", "Platform", false, false, 12_000, 4000),
        ("Priority Queue", "Platform", false, false, 9_000, 4000),
        ("Archive Storage", "Platform", false, false, 4_000, 4000),
        ("Sandbox Extra", "Platform", false, false, 6_000, 4000),
        ("Training", "Services", false, true, 30_000, 4100),
    ];
    specs
        .into_iter()
        .enumerate()
        .map(
            |(index, (name, family, flagship, service, price, gl))| Product {
                sf_id: format!("SF-PRD-{:03}", index + 1),
                ns_id: format!("NS-ITEM-{:03}", index + 1),
                name: name.to_string(),
                family: family.to_string(),
                flagship,
                service,
                price,
                gl,
            },
        )
        .collect()
}

struct RoleSpec {
    role: &'static str,
    department: &'static str,
    count: u16,
    salary: i64,
    sf: bool,
}

fn build_roster(divisor: u32, months: u16, rng: &mut ChaCha8Rng) -> Vec<Worker> {
    const ROLES: [RoleSpec; 9] = [
        RoleSpec {
            role: "engineer",
            department: "Engineering",
            count: 50,
            salary: 18_000_000,
            sf: false,
        },
        RoleSpec {
            role: "leader",
            department: "Executive",
            count: 38,
            salary: 22_000_000,
            sf: true,
        },
        RoleSpec {
            role: "finance",
            department: "Finance",
            count: 12,
            salary: 19_000_000,
            sf: true,
        },
        RoleSpec {
            role: "hr",
            department: "People",
            count: 10,
            salary: 8_500_000,
            sf: false,
        },
        RoleSpec {
            role: "gm",
            department: "Marketing",
            count: 40,
            salary: 12_000_000,
            sf: true,
        },
        RoleSpec {
            role: "sdr",
            department: "Sales",
            count: 50,
            salary: 7_000_000,
            sf: true,
        },
        RoleSpec {
            role: "cam",
            department: "Customer Accounts",
            count: 100,
            salary: 11_000_000,
            sf: true,
        },
        RoleSpec {
            role: "pam",
            department: "Partnerships",
            count: 50,
            salary: 13_000_000,
            sf: true,
        },
        RoleSpec {
            role: "csr",
            department: "Support",
            count: 50,
            salary: 5_800_000,
            sf: true,
        },
    ];
    const GIVEN: [&str; 12] = [
        "Avery", "Jordan", "Riley", "Casey", "Quinn", "Morgan", "Taylor", "Reese", "Parker",
        "Rowan", "Skyler", "Drew",
    ];
    const FAMILY: [&str; 12] = [
        "Nguyen", "Patel", "Garcia", "Kim", "Novak", "Silva", "Cohen", "Berg", "Okoye", "Sato",
        "Rossi", "Diallo",
    ];
    let mut workers = Vec::new();
    let mut seq = 0u32;
    let mut sf_seq = 0u32;
    for spec in ROLES {
        let count = if divisor == 1 {
            usize::from(spec.count)
        } else {
            usize::try_from((u32::from(spec.count) + divisor - 1) / divisor)
                .unwrap_or(1)
                .max(1)
        };
        for index in 0..count {
            seq += 1;
            let sf_user = if spec.sf {
                sf_seq += 1;
                Some(format!("SF-USR-{sf_seq:05}"))
            } else {
                None
            };
            let first = GIVEN[rng.random_range(0..GIVEN.len())];
            let last = FAMILY[rng.random_range(0..FAMILY.len())];
            workers.push(Worker {
                id: format!("WD{seq:05}"),
                canonical: format!("EMP-{seq:05}"),
                sf_user,
                ns_emp: format!("NS-EMP-{seq:05}"),
                first: first.to_string(),
                last: last.to_string(),
                email: format!("{first}.{last}.{seq}@harborline.example").to_lowercase(),
                department: spec.department.to_string(),
                title: role_title(spec.role, index),
                role: spec.role.to_string(),
                hire: hire_for(index, count, divisor, months),
                term: None,
                manager: None,
                base_annual: spec.salary,
            });
        }
    }
    let alumni = if divisor == 1 { 180 } else { 1 };
    for index in 0..alumni {
        seq += 1;
        sf_seq += 1;
        let first = GIVEN[index % GIVEN.len()];
        let last = FAMILY[index % FAMILY.len()];
        let term_month = if divisor == 1 { index % 48 } else { 0 };
        workers.push(Worker {
            id: format!("WD{seq:05}"),
            canonical: format!("EMP-{seq:05}"),
            sf_user: Some(format!("SF-USR-{sf_seq:05}")),
            ns_emp: format!("NS-EMP-{seq:05}"),
            first: first.to_string(),
            last: last.to_string(),
            email: format!("{first}.{last}.x{seq}@harborline.example").to_lowercase(),
            department: "Sales".to_string(),
            title: "Sales Development Representative".to_string(),
            role: "sdr".to_string(),
            hire: "2018-06-01".to_string(),
            term: Some(if divisor == 1 {
                month_start(term_month)
            } else {
                "2022-01-01".to_string()
            }),
            manager: None,
            base_annual: 7_000_000,
        });
    }
    let ceo = find_title(&workers, "CEO");
    let ceo_id = ceo.map(|index| workers[index].id.clone());
    let reports = [
        ("engineer", "CTO"),
        ("finance", "CFO"),
        ("hr", "CHRO"),
        ("gm", "CMO"),
        ("sdr", "CRO"),
        ("cam", "Chief Customer Officer"),
        ("pam", "VP Partnerships"),
        ("csr", "VP Support"),
    ];
    let managers: Vec<Option<String>> = workers
        .iter()
        .map(|worker| {
            if worker.title == "CEO" {
                return None;
            }
            if worker.role == "leader" || worker.role == "finance" {
                return ceo_id.clone();
            }
            let boss = reports
                .iter()
                .find(|(role, _)| *role == worker.role)
                .and_then(|(_, title)| find_title(&workers, title))
                .or(ceo);
            boss.map(|index| workers[index].id.clone())
        })
        .collect();
    for (worker, manager) in workers.iter_mut().zip(managers) {
        worker.manager = manager;
    }
    workers
}

fn role_title(role: &str, index: usize) -> String {
    match role {
        "leader" => [
            "CEO",
            "CTO",
            "CRO",
            "CMO",
            "Chief Customer Officer",
            "VP Partnerships",
            "CHRO",
            "VP Support",
        ]
        .get(index)
        .copied()
        .unwrap_or("Director")
        .to_string(),
        "finance" => [
            "CFO",
            "Controller",
            "Director of Revenue Accounting",
            "Director of Accounting",
            "Billing Manager",
            "AR Manager",
        ]
        .get(index)
        .copied()
        .unwrap_or("Accounting Manager")
        .to_string(),
        "engineer" => "Software Engineer".to_string(),
        "hr" => "HR Generalist".to_string(),
        "gm" => "Growth Marketer".to_string(),
        "sdr" => "Sales Development Representative".to_string(),
        "cam" => "Customer Account Manager".to_string(),
        "pam" => "Partner Account Manager".to_string(),
        "csr" => "Customer Service Representative".to_string(),
        _ => "Employee".to_string(),
    }
}

fn hire_for(index: usize, count: usize, divisor: u32, _months: u16) -> String {
    if divisor != 1 {
        return "2019-04-01".to_string();
    }
    let early = count * 250 / 400;
    if index < early {
        let slot = if early <= 1 {
            0
        } else {
            index * 47 / (early - 1)
        };
        add_months("2019-01-01", slot as i32)
    } else {
        let late = count - early;
        let slot = if late <= 1 {
            0
        } else {
            (index - early) * 47 / (late - 1)
        };
        month_start(slot)
    }
}

fn find_title(workers: &[Worker], title: &str) -> Option<usize> {
    workers.iter().position(|worker| worker.title == title)
}

fn write_profile(
    dir: &Path,
    seed: u64,
    months: usize,
    divisor: u32,
    as_of: &str,
) -> Result<(), WriteError> {
    #[derive(Serialize)]
    struct Meta<'a> {
        name: &'a str,
        profile: &'a str,
        seed: u64,
        months: usize,
        volume_divisor: u32,
        start: &'a str,
        as_of: &'a str,
    }
    let path = join_relative(dir, "meta/profile.json");
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    serde_json::to_writer_pretty(
        File::create(path)?,
        &Meta {
            name: "Harborline",
            profile: "harborline",
            seed,
            months,
            volume_divisor: divisor,
            start: "2023-01-01",
            as_of,
        },
    )?;
    Ok(())
}

fn write_summary(dir: &Path, summary: &HarborlineSummary) -> Result<(), WriteError> {
    #[derive(Serialize)]
    struct Row<'a> {
        months: u16,
        volume_divisor: u32,
        opening_customers: u32,
        active_customers_end: u32,
        ending_employees: u32,
        journal_debit_cents: i64,
        journal_credit_cents: i64,
        unbalanced_entries: u32,
        quota_errors: u32,
        commission_errors: u32,
        partner_fee_errors: u32,
        payroll_errors: u32,
        deferred_errors: u32,
        web_events: u64,
        bookings: u64,
        invoices: u64,
        payslips: u64,
        cases: u64,
        label: &'a str,
    }
    let path = join_relative(dir, "meta/summary.json");
    serde_json::to_writer_pretty(
        File::create(path)?,
        &Row {
            months: summary.months,
            volume_divisor: summary.volume_divisor,
            opening_customers: summary.opening_customers,
            active_customers_end: summary.active_customers_end,
            ending_employees: summary.ending_employees,
            journal_debit_cents: summary.journal_debit_cents,
            journal_credit_cents: summary.journal_credit_cents,
            unbalanced_entries: summary.unbalanced_entries,
            quota_errors: summary.quota_errors,
            commission_errors: summary.commission_errors,
            partner_fee_errors: summary.partner_fee_errors,
            payroll_errors: summary.payroll_errors,
            deferred_errors: summary.deferred_errors,
            web_events: summary.web_events,
            bookings: summary.bookings,
            invoices: summary.invoices,
            payslips: summary.payslips,
            cases: summary.cases,
            label: "harborline",
        },
    )?;
    Ok(())
}

fn write_catalog(dir: &Path) -> Result<(), WriteError> {
    write_harborline_catalog(dir)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_end_targets_match_the_agreed_counts() {
        assert_eq!(opening_logos(1), 6_500);
        assert_eq!(target_active(11, 1), 8_000);
        assert_eq!(target_active(47, 1), 15_000);
        assert_eq!(sub_days("2023-03-01", 1), "2023-02-28");
        assert_eq!(sub_days("2024-03-01", 1), "2024-02-29");
        let dates = spaced_dates("2023-03-01", "2023-03-15", 6);
        assert_eq!(dates.first().map(String::as_str), Some("2023-03-01"));
        assert_eq!(dates.last().map(String::as_str), Some("2023-03-15"));
        assert!(dates.windows(2).all(|pair| pair[0] <= pair[1]));
        assert!(sub_days("2023-03-15", 25).as_str() < "2023-03-01");
        assert_eq!(
            spaced_dates("2026-10-01", "2026-12-31", 1),
            vec!["2026-10-01".to_string()]
        );
    }

    #[test]
    fn full_roster_has_the_named_buckets() {
        let mut rng = ChaCha8Rng::seed_from_u64(7);
        let workers = build_roster(1, 48, &mut rng);
        let active: Vec<_> = workers
            .iter()
            .filter(|worker| worker.term.is_none())
            .collect();
        assert_eq!(active.len(), 400);
        let count = |role: &str| active.iter().filter(|worker| worker.role == role).count();
        assert_eq!(count("engineer"), 50);
        assert_eq!(count("leader") + count("finance"), 50);
        assert_eq!(count("finance"), 12);
        assert_eq!(count("hr"), 10);
        assert_eq!(count("gm"), 40);
        assert_eq!(count("sdr"), 50);
        assert_eq!(count("cam"), 100);
        assert_eq!(count("pam"), 50);
        assert_eq!(count("csr"), 50);
        let early = active
            .iter()
            .filter(|worker| employed(worker, "2023-01-31"))
            .count();
        assert!((240..=260).contains(&early), "early headcount {early}");
        assert!(workers.iter().any(|worker| worker.term.is_some()));
        assert!(active.iter().any(|worker| worker.title == "CFO"));
        assert!(
            active
                .iter()
                .any(|worker| worker.manager.is_none() && worker.title == "CEO")
        );
    }

    #[test]
    fn sample_world_balances_and_ties_out() {
        let dir = tempfile::tempdir().unwrap();
        let run = dir.path().join("harborline");
        let profile = HarborlineProfile {
            seed: 7,
            months: 3,
            volume_divisor: 40,
        };
        let report = generate_harborline(&profile, &run).unwrap();
        let summary = &report.summary;
        assert_eq!(summary.journal_debit_cents, summary.journal_credit_cents);
        assert_eq!(summary.unbalanced_entries, 0);
        assert_eq!(summary.quota_errors, 0);
        assert_eq!(summary.commission_errors, 0);
        assert_eq!(summary.partner_fee_errors, 0);
        assert_eq!(summary.payroll_errors, 0);
        assert_eq!(summary.deferred_errors, 0);
        assert_eq!(summary.active_customers_end, target_active(2, 40));
        assert!(summary.web_events > 0);
        assert!(summary.bookings > 0);
        assert!(summary.invoices > 0);
        assert!(summary.payslips > 0);
        assert!(summary.cases > 0);
        let catalog = fs::read_to_string(run.join("catalog.json")).unwrap();
        assert!(catalog.contains("hbl_analytics_prod_ingest"));
        assert!(catalog.contains("\"sfdc\""));
        assert!(catalog.contains("hbl_analytics_prod_mart"));
        assert!(run.join("meta").join("summary.json").is_file());
        assert!(run.join("raw/salesforce/quota_credit.parquet").is_file());
        assert!(
            run.join("raw/salesforce/commission_earning.parquet")
                .is_file()
        );
        assert!(run.join("raw/netsuite/journal_line.parquet").is_file());
        assert!(!run.join("raw/salesforce/lead.parquet").exists());
        assert!(!run.join("raw/salesforce/distribution.parquet").exists());
        assert!(!catalog.contains("lead.parquet"));
        let account_rows = report
            .tables
            .iter()
            .find(|table| table.relative_path == "raw/salesforce/account.parquet")
            .unwrap()
            .rows;
        let contact_rows = report
            .tables
            .iter()
            .find(|table| table.relative_path == "raw/salesforce/contact.parquet")
            .unwrap()
            .rows;
        assert!(contact_rows > 0);
        assert!(run.join("raw/salesforce/user.parquet").is_file());
        assert!(catalog.contains("user.parquet"));
        let account_path = run.join("raw/salesforce/account.parquet");
        let account_ids = string_column(&account_path, "account_id");
        let account_types = string_column(&account_path, "account_type");
        let created_dates = string_column(&account_path, "created_date");
        let names = string_column(&account_path, "name");
        let ns_customers = utf8_column(&account_path, "netsuite_customer_id");
        let ns_vendors = utf8_column(&account_path, "netsuite_vendor_id");
        assert_eq!(account_rows, account_ids.len());
        let mut latest: std::collections::HashMap<String, (String, String)> =
            std::collections::HashMap::new();
        for index in 0..account_ids.len() {
            let id = &account_ids[index];
            let date = &created_dates[index];
            let kind = &account_types[index];
            match latest.get(id) {
                Some((previous, _)) if previous.as_str() >= date.as_str() => {}
                _ => {
                    latest.insert(id.clone(), (date.clone(), kind.clone()));
                }
            }
            match account_types[index].as_str() {
                "customer" | "churned_customer" => assert!(ns_customers[index].is_some(), "{id}"),
                "partner" => {
                    assert!(ns_customers[index].is_none(), "{id}");
                    assert!(ns_vendors[index].is_some(), "{id}");
                }
                "prospect" => {
                    assert!(ns_customers[index].is_none(), "{id}");
                    assert!(ns_vendors[index].is_none(), "{id}");
                }
                other => panic!("unexpected account_type {other}"),
            }
            if names[index] == "DELETED" {
                assert_eq!(account_types[index], "churned_customer");
                assert!(ns_customers[index].is_some());
            }
        }
        assert!(
            account_ids.len() > latest.len(),
            "an account should keep more than one version"
        );
        assert!(latest.values().any(|(_, kind)| kind == "partner"));
        assert_eq!(
            latest
                .values()
                .filter(|(_, kind)| kind.as_str() == "customer")
                .count() as u32,
            summary.active_customers_end
        );
        let worker_path = run.join("raw/workday/worker.parquet");
        let worker_ids = string_column(&worker_path, "worker_id");
        let worker_status = string_column(&worker_path, "status");
        assert!(
            worker_status
                .iter()
                .all(|status| status == "active" || status == "deactivated")
        );
        assert!(worker_status.iter().any(|status| status == "active"));
        assert!(worker_status.iter().any(|status| status == "deactivated"));
        let user_path = run.join("raw/salesforce/user.parquet");
        let user_ids = string_column(&user_path, "user_id");
        let user_workers = string_column(&user_path, "worker_id");
        let user_status = string_column(&user_path, "status");
        assert!(!user_ids.is_empty());
        assert!(user_workers.len() < worker_ids.len());
        for worker_id in &user_workers {
            assert!(worker_ids.iter().any(|id| id == worker_id));
        }
        assert!(
            user_status
                .iter()
                .all(|status| status == "active" || status == "deactivated")
        );
        let customer_path = run.join("raw/netsuite/customer.parquet");
        let customer_status = string_column(&customer_path, "status");
        let customer_external = string_column(&customer_path, "external_id");
        assert_eq!(
            customer_status
                .iter()
                .filter(|status| status.as_str() == "active")
                .count() as u32,
            summary.active_customers_end
        );
        assert!(
            customer_status
                .iter()
                .all(|status| status == "active" || status == "deactivated")
        );
        let account_id_set: std::collections::HashSet<&String> = account_ids.iter().collect();
        for external_id in &customer_external {
            assert!(account_id_set.contains(external_id));
        }
        let vendor_path = run.join("raw/netsuite/vendor.parquet");
        let vendor_category = string_column(&vendor_path, "category");
        let vendor_external = utf8_column(&vendor_path, "external_id");
        let vendor_status = string_column(&vendor_path, "status");
        assert!(vendor_status.iter().all(|status| status == "active"));
        for index in 0..vendor_category.len() {
            if vendor_category[index] == "partner" {
                assert!(vendor_external[index].is_some());
            } else {
                assert!(vendor_external[index].is_none());
            }
        }
        let contact_types =
            string_column(&run.join("raw/salesforce/contact.parquet"), "contact_type");
        for value in &contact_types {
            assert!(
                matches!(
                    value.as_str(),
                    "contact" | "lead" | "customer" | "churned_customer"
                ),
                "{value}"
            );
        }
        assert!(contact_types.iter().any(|value| value == "contact"));
        let opp_path = run.join("raw/salesforce/opportunity.parquet");
        let opp_ids = string_column(&opp_path, "opportunity_id");
        let opp_accounts = string_column(&opp_path, "account_id");
        let opp_types = string_column(&opp_path, "opportunity_type");
        let opp_stages = i64_column(&opp_path, "stage_number");
        let opp_amounts = i64_column(&opp_path, "amount_cents");
        let opp_created = string_column(&opp_path, "created_date");
        let opp_close = string_column(&opp_path, "close_date");
        let opp_partner = utf8_column(&opp_path, "partner_id");
        let opp_partner_account = utf8_column(&opp_path, "partner_account_id");
        let opp_forecast = string_column(&opp_path, "forecast_category");
        assert!(!opp_ids.is_empty());
        assert!(opp_partner.iter().any(Option::is_some));
        let mut born: std::collections::HashMap<String, String> = std::collections::HashMap::new();
        for index in 0..account_ids.len() {
            let id = &account_ids[index];
            let date = &created_dates[index];
            match born.get(id) {
                Some(previous) if previous.as_str() <= date.as_str() => {}
                _ => {
                    born.insert(id.clone(), date.clone());
                }
            }
        }
        let mut account_of = std::collections::HashMap::new();
        let mut open_count = 0usize;
        for index in 0..opp_ids.len() {
            let account_born = born.get(&opp_accounts[index]).expect("opportunity account");
            assert!(
                opp_created[index].as_str() >= account_born.as_str(),
                "{} created before its account",
                opp_ids[index]
            );
            assert!(opp_created[index].as_str() <= opp_close[index].as_str());
            match &opp_partner[index] {
                Some(_) => assert!(opp_partner_account[index].is_some()),
                None => assert!(opp_partner_account[index].is_none()),
            }
            if let Some(partner_account) = &opp_partner_account[index] {
                assert!(account_id_set.contains(partner_account));
            }
            account_of.insert(opp_ids[index].clone(), opp_accounts[index].clone());
            match opp_stages[index] {
                1..=5 => {
                    open_count += 1;
                    assert!(opp_close[index].as_str() > "2023-03-31");
                    assert!(opp_created[index].as_str() <= "2023-03-31");
                    assert_eq!(opp_types[index], "New");
                    assert!(matches!(
                        opp_forecast[index].as_str(),
                        "Pipeline" | "Best Case" | "Commit"
                    ));
                }
                6 => assert_eq!(opp_forecast[index], "Closed"),
                7 => assert_eq!(opp_forecast[index], "Omitted"),
                other => panic!("unexpected stage {other}"),
            }
        }
        assert!(open_count > 0, "open pipeline count {open_count}");
        assert!(open_count < 400, "open pipeline count {open_count}");
        let hist_path = run.join("raw/salesforce/opportunity_history.parquet");
        let hist_opps = string_column(&hist_path, "opportunity_id");
        let hist_dates = string_column(&hist_path, "entered_date");
        let mut hist_min: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();
        let mut hist_max: std::collections::HashMap<String, String> =
            std::collections::HashMap::new();
        for index in 0..hist_opps.len() {
            let id = &hist_opps[index];
            let date = &hist_dates[index];
            let account = account_of.get(id).expect("history opportunity");
            let account_born = born.get(account).expect("history account");
            assert!(
                date.as_str() >= account_born.as_str(),
                "{id} entered {date} before account {account_born}"
            );
            match hist_min.get(id) {
                Some(previous) if previous.as_str() <= date.as_str() => {}
                _ => {
                    hist_min.insert(id.clone(), date.clone());
                }
            }
            match hist_max.get(id) {
                Some(previous) if previous.as_str() >= date.as_str() => {}
                _ => {
                    hist_max.insert(id.clone(), date.clone());
                }
            }
        }
        for index in 0..opp_ids.len() {
            let id = &opp_ids[index];
            assert_eq!(
                hist_min.get(id).map(String::as_str),
                Some(opp_created[index].as_str())
            );
            let last = hist_max.get(id).map(String::as_str).unwrap();
            if opp_stages[index] >= 6 {
                assert_eq!(last, opp_close[index].as_str(), "{id}");
            } else {
                assert!(last <= "2023-03-31", "{id} {last}");
                assert!(last < opp_close[index].as_str());
            }
        }
        let line_path = run.join("raw/salesforce/opportunity_line.parquet");
        let line_opps = string_column(&line_path, "opportunity_id");
        let line_amounts = i64_column(&line_path, "amount_cents");
        let line_products = string_column(&line_path, "product_id");
        let mut line_sum: std::collections::HashMap<String, i64> = std::collections::HashMap::new();
        for index in 0..line_opps.len() {
            assert!(line_products[index].starts_with("SF-PRD-"));
            *line_sum.entry(line_opps[index].clone()).or_default() += line_amounts[index];
        }
        for index in 0..opp_ids.len() {
            let id = &opp_ids[index];
            let sum = line_sum.get(id).copied().unwrap_or(0);
            if opp_stages[index] == 6 {
                assert!(sum > 0, "{id}");
                if opp_types[index] == "Renewal" {
                    assert!(sum <= opp_amounts[index], "{id} lines {sum}");
                } else {
                    assert_eq!(sum, opp_amounts[index], "{id} {}", opp_types[index]);
                }
            } else {
                assert_eq!(sum, 0, "{id}");
            }
        }
        let product_ns = string_column(
            &run.join("raw/salesforce/product.parquet"),
            "netsuite_item_id",
        );
        assert_eq!(product_ns.len(), 30);
        assert!(product_ns.iter().all(|id| id.starts_with("NS-ITEM-")));
        assert!(catalog.contains("opportunity_line.parquet"));
        assert!(identity_removed(true, 200));
        assert!(!identity_removed(true, 201));
        assert!(!identity_removed(false, 200));
        let again = generate_harborline(&profile, &run).unwrap_err();
        assert!(matches!(again, WriteError::AlreadyExists(_)));
    }

    fn i64_column(path: &std::path::Path, column: &str) -> Vec<i64> {
        use arrow_array::{Array, Int64Array};
        use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
        use std::fs::File;

        let file = File::open(path).unwrap();
        let reader = ParquetRecordBatchReaderBuilder::try_new(file)
            .unwrap()
            .build()
            .unwrap();
        let mut values = Vec::new();
        for batch in reader {
            let batch = batch.unwrap();
            let array = batch
                .column_by_name(column)
                .unwrap_or_else(|| panic!("missing column {column}"))
                .as_any()
                .downcast_ref::<Int64Array>()
                .unwrap_or_else(|| panic!("{column} is not int64"));
            for index in 0..array.len() {
                assert!(!array.is_null(index), "{column} null");
                values.push(array.value(index));
            }
        }
        values
    }

    fn string_column(path: &std::path::Path, column: &str) -> Vec<String> {
        utf8_column(path, column)
            .into_iter()
            .map(|value| value.unwrap_or_else(|| panic!("{column} has a null")))
            .collect()
    }

    fn utf8_column(path: &std::path::Path, column: &str) -> Vec<Option<String>> {
        use arrow_array::{Array, StringArray};
        use parquet::arrow::arrow_reader::ParquetRecordBatchReaderBuilder;
        use std::fs::File;

        let file = File::open(path).unwrap();
        let reader = ParquetRecordBatchReaderBuilder::try_new(file)
            .unwrap()
            .build()
            .unwrap();
        let mut values = Vec::new();
        for batch in reader {
            let batch = batch.unwrap();
            let array = batch
                .column_by_name(column)
                .unwrap_or_else(|| panic!("missing column {column}"))
                .as_any()
                .downcast_ref::<StringArray>()
                .unwrap_or_else(|| panic!("{column} is not utf8"));
            for index in 0..array.len() {
                if array.is_null(index) {
                    values.push(None);
                } else {
                    values.push(Some(array.value(index).to_string()));
                }
            }
        }
        values
    }
}
