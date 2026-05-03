//! Pure-function electrical calculations used by the calculator overlay.

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Phase {
    Single2, // 単相 2 線
    Single3, // 単相 3 線
    Three3,  // 三相 3 線
}

impl Phase {
    /// Voltage-drop coefficient k for ΔV = k · L · I / (1000 · A) [mm²].
    /// Single 2-wire: 35.6, Single 3-wire (line-to-neutral): 17.8, Three 3-wire: 30.8.
    pub fn k(self) -> f64 {
        match self {
            Phase::Single2 => 35.6,
            Phase::Single3 => 17.8,
            Phase::Three3 => 30.8,
        }
    }
    pub fn label(self) -> &'static str {
        match self {
            Phase::Single2 => "単相2線",
            Phase::Single3 => "単相3線",
            Phase::Three3 => "三相3線",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Phase::Single2 => Phase::Single3,
            Phase::Single3 => Phase::Three3,
            Phase::Three3 => Phase::Single2,
        }
    }
}

/// Voltage drop in volts (simple form, no reactance).
pub fn voltage_drop(phase: Phase, length_m: f64, current_a: f64, area_mm2: f64) -> Option<f64> {
    if area_mm2 <= 0.0 { return None; }
    Some(phase.k() * length_m * current_a / (1000.0 * area_mm2))
}

pub fn drop_percent(drop_v: f64, supply_v: f64) -> Option<f64> {
    if supply_v <= 0.0 { return None; }
    Some(drop_v / supply_v * 100.0)
}

/// Reverse-solve for the minimum cross-section that keeps the drop below
/// `allowed_drop_pct` of the supply voltage.
pub fn min_area_for_drop(
    phase: Phase,
    length_m: f64,
    current_a: f64,
    supply_v: f64,
    allowed_drop_pct: f64,
) -> Option<f64> {
    if allowed_drop_pct <= 0.0 || supply_v <= 0.0 { return None; }
    let allowed_drop_v = supply_v * allowed_drop_pct / 100.0;
    if allowed_drop_v <= 0.0 { return None; }
    Some(phase.k() * length_m * current_a / (1000.0 * allowed_drop_v))
}

/// Standard JIS conductor sizes (mm²) — for "round up to next standard size".
pub const STD_AREAS: &[f64] = &[
    1.25, 2.0, 3.5, 5.5, 8.0, 14.0, 22.0, 38.0, 60.0, 100.0, 150.0, 200.0, 250.0, 325.0,
];

pub fn next_standard_area(min_mm2: f64) -> Option<f64> {
    STD_AREAS.iter().copied().find(|a| *a >= min_mm2)
}

/// Convert a load in kW to current in A.
/// Single 2-wire: I = P / (V·cosφ)
/// Single 3-wire: I = P / (V·cosφ)  — phase voltage 100V
/// Three 3-wire:  I = P / (√3·V·cosφ)
pub fn current_from_kw(phase: Phase, load_kw: f64, supply_v: f64, cos_phi: f64) -> Option<f64> {
    if supply_v <= 0.0 || cos_phi <= 0.0 { return None; }
    let p_w = load_kw * 1000.0;
    let i = match phase {
        Phase::Single2 | Phase::Single3 => p_w / (supply_v * cos_phi),
        Phase::Three3                  => p_w / ((3.0_f64).sqrt() * supply_v * cos_phi),
    };
    Some(i)
}

/// Capacitor kvar required to improve PF from `cos_phi_old` to `cos_phi_new`.
/// Q = P · (tanφ_old − tanφ_new)
pub fn pf_correction_kvar(load_kw: f64, cos_phi_old: f64, cos_phi_new: f64) -> Option<f64> {
    if !(0.0..=1.0).contains(&cos_phi_old) || !(0.0..=1.0).contains(&cos_phi_new) { return None; }
    let tan_old = (1.0 - cos_phi_old.powi(2)).sqrt() / cos_phi_old;
    let tan_new = (1.0 - cos_phi_new.powi(2)).sqrt() / cos_phi_new;
    Some(load_kw * (tan_old - tan_new).max(0.0))
}

/// JIS standard breaker (配線用遮断器) frame ratings (A).
pub const STD_BREAKERS: &[f64] = &[
    15.0, 20.0, 30.0, 40.0, 50.0, 60.0, 75.0, 100.0, 125.0, 150.0, 175.0, 200.0, 225.0, 250.0,
];

/// Recommend the smallest standard breaker ≥ 1.25 × continuous load current
/// (内線規程の簡易判断、連続負荷を想定)。
pub fn recommend_breaker(load_current_a: f64) -> Option<f64> {
    if load_current_a <= 0.0 { return None; }
    let target = load_current_a * 1.25;
    STD_BREAKERS.iter().copied().find(|b| *b >= target)
}

/// Three-phase short-circuit current (A) on the secondary of a transformer
/// of capacity `kva` and percent impedance `pct_z`, secondary line voltage `v_ll`.
/// Is = (100 / %Z) · (kVA · 1000) / (√3 · V)
pub fn short_circuit_current_three_phase(kva: f64, pct_z: f64, v_ll: f64) -> Option<f64> {
    if pct_z <= 0.0 || v_ll <= 0.0 { return None; }
    let i_n = kva * 1000.0 / ((3.0_f64).sqrt() * v_ll);
    Some(100.0 / pct_z * i_n)
}

/// Approximate ampacity for 600 V CV cable (3-core, 30 ℃ ambient, in air).
/// Source values: 内線規程 / 電技解釈代表値. Returns None if the size isn't in
/// the lookup — the calculator UI shows "—" so the user knows to verify.
pub fn ampacity_cv(area_mm2: f64) -> Option<f64> {
    let table: &[(f64, f64)] = &[
        (1.25, 19.0),
        (2.0,  27.0),
        (3.5,  37.0),
        (5.5,  49.0),
        (8.0,  61.0),
        (14.0, 88.0),
        (22.0, 115.0),
        (38.0, 162.0),
        (60.0, 217.0),
        (100.0, 298.0),
    ];
    for (a, i) in table {
        if (a - area_mm2).abs() < 0.01 {
            return Some(*i);
        }
    }
    None
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum GroundClass { A, B, C, D }

impl GroundClass {
    pub fn label(self) -> &'static str {
        match self {
            GroundClass::A => "A種",
            GroundClass::B => "B種",
            GroundClass::C => "C種",
            GroundClass::D => "D種",
        }
    }
    pub fn next(self) -> Self {
        match self {
            GroundClass::A => GroundClass::B,
            GroundClass::B => GroundClass::C,
            GroundClass::C => GroundClass::D,
            GroundClass::D => GroundClass::A,
        }
    }
    /// Maximum permitted earth resistance (Ω) under standard conditions.
    /// B種 depends on the high-side ground-fault current — caller must compute.
    pub fn max_ohm(self) -> Option<f64> {
        match self {
            GroundClass::A => Some(10.0),
            GroundClass::B => None, // 150 / Ig (or 300 / Ig, 600 / Ig)
            GroundClass::C => Some(10.0),
            GroundClass::D => Some(100.0),
        }
    }
    pub fn note(self) -> &'static str {
        match self {
            GroundClass::A => "高圧・特別高圧機器の鉄台等",
            GroundClass::B => "150 / Ig Ω（高圧側1線地絡電流に依存）",
            GroundClass::C => "300V超の低圧機器（漏電遮断器併用で500Ω以下）",
            GroundClass::D => "300V以下の低圧機器（漏電遮断器併用で500Ω以下）",
        }
    }
}
