//! Symptom catalog and a transparent, weighted matching engine. It maps
//! symptoms to body systems and ranks possible conditions; red flags always
//! override the ranking with an emergency recommendation.

use serde::Serialize;

use crate::localization::{Locale, message};

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Symptom {
    pub id: &'static str,
    pub label: &'static str,
    pub system: &'static str,
    pub organ: &'static str,
    pub red_flag: bool,
}

pub const DISCLAIMER: &str = "Hasil ini adalah skrining edukatif, bukan diagnosis medis. Segera hubungi layanan darurat bila gejala berat atau memburuk.";

pub const MODEL_VERSION: &str = "symptom-rules-v1";

pub const SYMPTOMS: &[Symptom] = &[
    Symptom {
        id: "fever",
        label: "Demam",
        system: "Imun",
        organ: "Sistem imun",
        red_flag: false,
    },
    Symptom {
        id: "fatigue",
        label: "Kelelahan",
        system: "Umum",
        organ: "Seluruh tubuh",
        red_flag: false,
    },
    Symptom {
        id: "headache",
        label: "Sakit kepala",
        system: "Saraf",
        organ: "Otak",
        red_flag: false,
    },
    Symptom {
        id: "dizziness",
        label: "Pusing",
        system: "Saraf",
        organ: "Otak & telinga dalam",
        red_flag: false,
    },
    Symptom {
        id: "confusion",
        label: "Kebingungan",
        system: "Saraf",
        organ: "Otak",
        red_flag: true,
    },
    Symptom {
        id: "seizure",
        label: "Kejang",
        system: "Saraf",
        organ: "Otak",
        red_flag: true,
    },
    Symptom {
        id: "vision_changes",
        label: "Perubahan penglihatan",
        system: "Saraf",
        organ: "Mata",
        red_flag: false,
    },
    Symptom {
        id: "numbness",
        label: "Kesemutan / mati rasa",
        system: "Saraf",
        organ: "Saraf tepi",
        red_flag: false,
    },
    Symptom {
        id: "chest_pain",
        label: "Nyeri dada",
        system: "Kardiovaskular",
        organ: "Jantung",
        red_flag: true,
    },
    Symptom {
        id: "palpitations",
        label: "Jantung berdebar",
        system: "Kardiovaskular",
        organ: "Jantung",
        red_flag: false,
    },
    Symptom {
        id: "shortness_of_breath",
        label: "Sesak napas",
        system: "Pernapasan",
        organ: "Paru-paru",
        red_flag: true,
    },
    Symptom {
        id: "fainting",
        label: "Pingsan",
        system: "Kardiovaskular",
        organ: "Jantung & otak",
        red_flag: true,
    },
    Symptom {
        id: "leg_swelling",
        label: "Bengkak kaki",
        system: "Kardiovaskular",
        organ: "Jantung & ginjal",
        red_flag: false,
    },
    Symptom {
        id: "cough",
        label: "Batuk",
        system: "Pernapasan",
        organ: "Paru-paru",
        red_flag: false,
    },
    Symptom {
        id: "sore_throat",
        label: "Sakit tenggorokan",
        system: "Pernapasan",
        organ: "Tenggorokan",
        red_flag: false,
    },
    Symptom {
        id: "runny_nose",
        label: "Hidung berair",
        system: "Pernapasan",
        organ: "Hidung",
        red_flag: false,
    },
    Symptom {
        id: "wheezing",
        label: "Mengi",
        system: "Pernapasan",
        organ: "Paru-paru",
        red_flag: false,
    },
    Symptom {
        id: "nausea",
        label: "Mual",
        system: "Pencernaan",
        organ: "Lambung",
        red_flag: false,
    },
    Symptom {
        id: "vomiting",
        label: "Muntah",
        system: "Pencernaan",
        organ: "Lambung",
        red_flag: false,
    },
    Symptom {
        id: "diarrhea",
        label: "Diare",
        system: "Pencernaan",
        organ: "Usus",
        red_flag: false,
    },
    Symptom {
        id: "constipation",
        label: "Sembelit",
        system: "Pencernaan",
        organ: "Usus",
        red_flag: false,
    },
    Symptom {
        id: "abdominal_pain",
        label: "Nyeri perut",
        system: "Pencernaan",
        organ: "Perut",
        red_flag: false,
    },
    Symptom {
        id: "joint_pain",
        label: "Nyeri sendi",
        system: "Muskuloskeletal",
        organ: "Sendi",
        red_flag: false,
    },
    Symptom {
        id: "back_pain",
        label: "Nyeri punggung",
        system: "Muskuloskeletal",
        organ: "Tulang belakang",
        red_flag: false,
    },
    Symptom {
        id: "muscle_weakness",
        label: "Kelemahan otot",
        system: "Muskuloskeletal",
        organ: "Otot",
        red_flag: false,
    },
    Symptom {
        id: "rash",
        label: "Ruam kulit",
        system: "Kulit",
        organ: "Kulit",
        red_flag: false,
    },
    Symptom {
        id: "itching",
        label: "Gatal",
        system: "Kulit",
        organ: "Kulit",
        red_flag: false,
    },
    Symptom {
        id: "burning_urination",
        label: "Nyeri saat kencing",
        system: "Urinaria",
        organ: "Kandung kemih",
        red_flag: false,
    },
    Symptom {
        id: "frequent_urination",
        label: "Sering kencing",
        system: "Urinaria",
        organ: "Ginjal & kandung kemih",
        red_flag: false,
    },
    Symptom {
        id: "excessive_thirst",
        label: "Haus berlebihan",
        system: "Endokrin",
        organ: "Pankreas & ginjal",
        red_flag: false,
    },
    Symptom {
        id: "weight_loss",
        label: "Turun berat badan",
        system: "Endokrin",
        organ: "Metabolisme",
        red_flag: false,
    },
    Symptom {
        id: "slow_healing",
        label: "Luka sulit sembuh",
        system: "Endokrin",
        organ: "Metabolisme",
        red_flag: false,
    },
    Symptom {
        id: "anxiety",
        label: "Cemas",
        system: "Mental",
        organ: "Otak",
        red_flag: false,
    },
    Symptom {
        id: "insomnia",
        label: "Susah tidur",
        system: "Mental",
        organ: "Otak",
        red_flag: false,
    },
];

struct Condition {
    id: &'static str,
    name: &'static str,
    severity: &'static str,
    note: &'static str,
    red_flag_condition: bool,
    symptoms: &'static [(&'static str, f64)],
}

const CONDITIONS: &[Condition] = &[
    Condition {
        id: "influenza",
        name: "Influenza",
        severity: "moderate",
        note: "Infeksi virus; biasanya membaik 1-2 minggu dengan istirahat.",
        red_flag_condition: false,
        symptoms: &[
            ("fever", 3.0),
            ("cough", 2.0),
            ("sore_throat", 2.0),
            ("fatigue", 1.5),
            ("headache", 1.0),
        ],
    },
    Condition {
        id: "common_cold",
        name: "Pilek",
        severity: "mild",
        note: "Pilek ringan sering sembuh sendiri dalam beberapa hari.",
        red_flag_condition: false,
        symptoms: &[
            ("runny_nose", 3.0),
            ("sore_throat", 2.0),
            ("cough", 2.0),
            ("fever", 1.0),
        ],
    },
    Condition {
        id: "acute_coronary",
        name: "Gangguan jantung akut",
        severity: "severe",
        note: "Nyeri dada dengan sesak atau pingsan butuh penanganan darurat.",
        red_flag_condition: true,
        symptoms: &[
            ("chest_pain", 5.0),
            ("shortness_of_breath", 3.0),
            ("fainting", 2.0),
            ("palpitations", 1.5),
        ],
    },
    Condition {
        id: "gastroenteritis",
        name: "Gastroenteritis",
        severity: "moderate",
        note: "Pastikan hidrasi; waspadai tanda dehidrasi.",
        red_flag_condition: false,
        symptoms: &[
            ("diarrhea", 3.0),
            ("vomiting", 2.0),
            ("abdominal_pain", 2.0),
            ("nausea", 2.0),
            ("fever", 1.0),
        ],
    },
    Condition {
        id: "migraine",
        name: "Migrain",
        severity: "moderate",
        note: "Sakit kepala berdenyut, bisa disertai mual dan sensitif cahaya.",
        red_flag_condition: false,
        symptoms: &[
            ("headache", 4.0),
            ("vision_changes", 2.0),
            ("nausea", 1.5),
            ("dizziness", 1.0),
        ],
    },
    Condition {
        id: "hypertensive_symptoms",
        name: "Keluhan tekanan darah tinggi",
        severity: "moderate",
        note: "Tekanan darah tinggi sering tanpa gejala; ukur secara rutin.",
        red_flag_condition: false,
        symptoms: &[
            ("headache", 2.0),
            ("dizziness", 2.0),
            ("vision_changes", 1.5),
            ("palpitations", 1.0),
        ],
    },
    Condition {
        id: "anemia",
        name: "Anemia",
        severity: "moderate",
        note: "Kelelahan, pusing, dan sesak ringan perlu cek darah.",
        red_flag_condition: false,
        symptoms: &[
            ("fatigue", 3.0),
            ("dizziness", 2.0),
            ("shortness_of_breath", 1.5),
            ("headache", 1.0),
        ],
    },
    Condition {
        id: "anxiety_disorder",
        name: "Kecemasan",
        severity: "mild",
        note: "Cemas dengan jantung berdebar bisa mereda dengan teknik relaksasi.",
        red_flag_condition: false,
        symptoms: &[
            ("anxiety", 3.0),
            ("palpitations", 2.0),
            ("insomnia", 1.5),
            ("dizziness", 1.0),
        ],
    },
    Condition {
        id: "uti",
        name: "Infeksi saluran kemih",
        severity: "moderate",
        note: "Nyeri saat kencing dengan frekuensi meningkat perlu evaluasi.",
        red_flag_condition: false,
        symptoms: &[
            ("burning_urination", 4.0),
            ("frequent_urination", 3.0),
            ("abdominal_pain", 1.0),
            ("fever", 1.0),
        ],
    },
    Condition {
        id: "muscle_strain",
        name: "Ketegangan otot",
        severity: "mild",
        note: "Istirahatkan area yang nyeri, lalu gerakkan perlahan.",
        red_flag_condition: false,
        symptoms: &[("back_pain", 2.5), ("joint_pain", 2.0), ("muscle_weakness", 1.0)],
    },
    Condition {
        id: "dehydration",
        name: "Dehidrasi",
        severity: "moderate",
        note: "Minum air bertahap; waspadai pusing berat atau jarang kencing.",
        red_flag_condition: false,
        symptoms: &[
            ("excessive_thirst", 3.0),
            ("dizziness", 2.0),
            ("fatigue", 2.0),
            ("headache", 1.0),
        ],
    },
    Condition {
        id: "diabetes_concern",
        name: "Kecurigaan gangguan metabolik/gula darah",
        severity: "moderate",
        note: "Haus berlebihan dan sering kencing perlu pemeriksaan gula darah.",
        red_flag_condition: false,
        symptoms: &[
            ("excessive_thirst", 3.0),
            ("frequent_urination", 3.0),
            ("weight_loss", 2.0),
            ("slow_healing", 2.0),
            ("fatigue", 1.0),
        ],
    },
    Condition {
        id: "asthma_like",
        name: "Gangguan saluran napas",
        severity: "moderate",
        note: "Mengi dan batuk berulang perlu dievaluasi fungsi paru.",
        red_flag_condition: false,
        symptoms: &[("wheezing", 3.0), ("shortness_of_breath", 2.5), ("cough", 2.0)],
    },
];

#[laravel::input]
#[derive(Debug, Clone, Default)]
#[serde(rename_all = "camelCase", default)]
pub struct SymptomInput {
    pub symptom_ids: Vec<String>,
    pub severity: String,
    pub duration_days: i32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ConditionMatch {
    pub id: String,
    pub name: String,
    pub match_percent: i32,
    pub severity: String,
    pub matched_symptoms: Vec<String>,
    pub note: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BodySystemSummary {
    pub system: String,
    pub organs: Vec<String>,
    pub symptoms: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SymptomAssessment {
    pub urgency: String,
    pub urgency_label: String,
    pub possible_conditions: Vec<ConditionMatch>,
    pub body_systems: Vec<BodySystemSummary>,
    pub red_flags: Vec<String>,
    pub recommendations: Vec<String>,
    pub model_version: String,
    pub disclaimer: String,
}

pub fn catalog() -> Vec<Symptom> {
    SYMPTOMS.to_vec()
}

/// Catalog with display labels resolved for the requested locale. Stable ids
/// never change.
pub fn catalog_in(locale: Locale) -> Vec<Symptom> {
    SYMPTOMS
        .iter()
        .map(|symptom| {
            let mut item = symptom.clone();
            item.label = symptom_label(symptom, locale);
            item.system = system_label(symptom.system, locale);
            item.organ = organ_label(symptom.organ, locale);
            item
        })
        .collect()
}

pub fn find_symptom(id: &str) -> Option<&'static Symptom> {
    SYMPTOMS.iter().find(|symptom| symptom.id == id)
}

pub fn assess(input: &SymptomInput) -> SymptomAssessment {
    assess_in(input, Locale::Id)
}

pub fn assess_in(input: &SymptomInput, locale: Locale) -> SymptomAssessment {
    let selected: Vec<&Symptom> = input
        .symptom_ids
        .iter()
        .filter_map(|id| find_symptom(id.trim()))
        .collect();
    let selected_ids: Vec<&str> = selected.iter().map(|symptom| symptom.id).collect();

    let mut matches: Vec<ConditionMatch> = CONDITIONS
        .iter()
        .filter_map(|condition| {
            let matched: Vec<(&str, f64)> = condition
                .symptoms
                .iter()
                .filter(|(id, _)| selected_ids.contains(id))
                .copied()
                .collect();
            if matched.is_empty() {
                return None;
            }
            let total_weight: f64 = condition.symptoms.iter().map(|(_, weight)| weight).sum();
            let matched_weight: f64 = matched.iter().map(|(_, weight)| weight).sum();
            let overlap = (matched.len() as f64 / condition.symptoms.len() as f64).min(1.0);
            let mut percent = ((matched_weight / total_weight) * 80.0 + overlap * 20.0).min(95.0);
            if condition.red_flag_condition && selected.iter().any(|symptom| symptom.red_flag) {
                percent = (percent + 5.0).min(95.0);
            }
            if percent < 20.0 {
                return None;
            }
            Some(ConditionMatch {
                id: condition.id.to_string(),
                name: condition_name(condition.id, locale).to_string(),
                match_percent: percent.round() as i32,
                severity: condition.severity.to_string(),
                matched_symptoms: matched
                    .iter()
                    .filter_map(|(id, _)| find_symptom(id).map(|symptom| symptom_label(symptom, locale).to_string()))
                    .collect(),
                note: condition_note(condition.id, locale).to_string(),
            })
        })
        .collect();
    matches.sort_by_key(|item| std::cmp::Reverse(item.match_percent));
    matches.truncate(5);

    let red_flags: Vec<String> = selected
        .iter()
        .filter(|symptom| symptom.red_flag)
        .map(|symptom| symptom_label(symptom, locale).to_string())
        .collect();

    let severity = input.severity.to_lowercase();
    let top = matches.first().map(|item| item.match_percent).unwrap_or(0);
    let (urgency, urgency_key) = if !red_flags.is_empty() {
        ("emergency", "urgency_emergency")
    } else if severity == "severe" && top >= 50 {
        ("urgent", "urgency_urgent")
    } else if top >= 60 || input.duration_days >= 7 {
        ("consult_doctor", "urgency_consult_doctor")
    } else {
        ("self_care", "urgency_self_care")
    };
    let urgency_label = message(locale, urgency_key);

    let mut recommendations = Vec::new();
    match urgency {
        "emergency" => {
            recommendations.push(t(
                locale,
                "Hubungi layanan darurat atau segera ke IGD terdekat.",
                "Call emergency services or go to the nearest emergency department.",
            ));
            recommendations.push(t(
                locale,
                "Jangan mengemudi sendiri; minta bantuan orang lain.",
                "Do not drive yourself; ask someone else for help.",
            ));
        }
        "urgent" => {
            recommendations.push(t(
                locale,
                "Periksa ke dokter atau klinik hari ini.",
                "See a doctor or clinic today.",
            ));
            recommendations.push(t(
                locale,
                "Batasi aktivitas berat sampai dievaluasi.",
                "Limit strenuous activity until evaluated.",
            ));
        }
        "consult_doctor" => {
            recommendations.push(t(
                locale,
                "Buat janji konsultasi dalam 1-3 hari.",
                "Book a consultation within 1-3 days.",
            ));
            recommendations.push(t(
                locale,
                "Catat gejala, durasi, dan obat yang sudah diminum.",
                "Note your symptoms, duration, and any medication taken.",
            ));
        }
        _ => {
            recommendations.push(t(
                locale,
                "Istirahat cukup, minum air, dan pantau gejala.",
                "Rest well, drink water, and monitor symptoms.",
            ));
            recommendations.push(t(
                locale,
                "Cari bantuan bila gejala memburuk atau muncul tanda bahaya.",
                "Seek help if symptoms worsen or danger signs appear.",
            ));
        }
    }
    recommendations.push(t(
        locale,
        "Ukur denyut nadi dan tekanan darah bila memiliki alat.",
        "Measure your pulse and blood pressure if you have the equipment.",
    ));

    let mut systems: Vec<BodySystemSummary> = Vec::new();
    for symptom in &selected {
        let system = system_label(symptom.system, locale);
        let organ = organ_label(symptom.organ, locale);
        let label = symptom_label(symptom, locale);
        match systems.iter_mut().find(|summary| summary.system == system) {
            Some(summary) => {
                if !summary.organs.contains(&organ.to_string()) {
                    summary.organs.push(organ.to_string());
                }
                summary.symptoms.push(label.to_string());
            }
            None => systems.push(BodySystemSummary {
                system: system.to_string(),
                organs: vec![organ.to_string()],
                symptoms: vec![label.to_string()],
            }),
        }
    }

    SymptomAssessment {
        urgency: urgency.to_string(),
        urgency_label: urgency_label.to_string(),
        possible_conditions: matches,
        body_systems: systems,
        red_flags,
        recommendations,
        model_version: MODEL_VERSION.to_string(),
        disclaimer: message(locale, "disclaimer_symptoms").to_string(),
    }
}

fn t(locale: Locale, id: &'static str, en: &'static str) -> String {
    match locale {
        Locale::Id => id,
        Locale::En => en,
    }
    .to_string()
}

fn symptom_label(symptom: &Symptom, locale: Locale) -> &'static str {
    match (symptom.id, locale) {
        (_, Locale::Id) => symptom.label,
        ("fever", Locale::En) => "Fever",
        ("fatigue", Locale::En) => "Fatigue",
        ("headache", Locale::En) => "Headache",
        ("dizziness", Locale::En) => "Dizziness",
        ("confusion", Locale::En) => "Confusion",
        ("seizure", Locale::En) => "Seizure",
        ("vision_changes", Locale::En) => "Vision changes",
        ("numbness", Locale::En) => "Numbness / tingling",
        ("chest_pain", Locale::En) => "Chest pain",
        ("palpitations", Locale::En) => "Palpitations",
        ("shortness_of_breath", Locale::En) => "Shortness of breath",
        ("fainting", Locale::En) => "Fainting",
        ("leg_swelling", Locale::En) => "Leg swelling",
        ("cough", Locale::En) => "Cough",
        ("sore_throat", Locale::En) => "Sore throat",
        ("runny_nose", Locale::En) => "Runny nose",
        ("wheezing", Locale::En) => "Wheezing",
        ("nausea", Locale::En) => "Nausea",
        ("vomiting", Locale::En) => "Vomiting",
        ("diarrhea", Locale::En) => "Diarrhea",
        ("constipation", Locale::En) => "Constipation",
        ("abdominal_pain", Locale::En) => "Abdominal pain",
        ("joint_pain", Locale::En) => "Joint pain",
        ("back_pain", Locale::En) => "Back pain",
        ("muscle_weakness", Locale::En) => "Muscle weakness",
        ("rash", Locale::En) => "Rash",
        ("itching", Locale::En) => "Itching",
        ("burning_urination", Locale::En) => "Burning when urinating",
        ("frequent_urination", Locale::En) => "Frequent urination",
        ("excessive_thirst", Locale::En) => "Excessive thirst",
        ("weight_loss", Locale::En) => "Weight loss",
        ("slow_healing", Locale::En) => "Slow-healing wounds",
        ("anxiety", Locale::En) => "Anxiety",
        ("insomnia", Locale::En) => "Insomnia",
        _ => symptom.label,
    }
}

fn system_label(system: &'static str, locale: Locale) -> &'static str {
    match (system, locale) {
        (_, Locale::Id) => system,
        ("Imun", Locale::En) => "Immune",
        ("Umum", Locale::En) => "General",
        ("Saraf", Locale::En) => "Nervous",
        ("Kardiovaskular", Locale::En) => "Cardiovascular",
        ("Pernapasan", Locale::En) => "Respiratory",
        ("Pencernaan", Locale::En) => "Digestive",
        ("Muskuloskeletal", Locale::En) => "Musculoskeletal",
        ("Kulit", Locale::En) => "Skin",
        ("Urinaria", Locale::En) => "Urinary",
        ("Endokrin", Locale::En) => "Endocrine",
        ("Mental", Locale::En) => "Mental",
        _ => system,
    }
}

fn organ_label(organ: &'static str, locale: Locale) -> &'static str {
    match (organ, locale) {
        (_, Locale::Id) => organ,
        ("Sistem imun", Locale::En) => "Immune system",
        ("Seluruh tubuh", Locale::En) => "Whole body",
        ("Otak", Locale::En) => "Brain",
        ("Otak & telinga dalam", Locale::En) => "Brain & inner ear",
        ("Mata", Locale::En) => "Eyes",
        ("Jantung", Locale::En) => "Heart",
        ("Paru-paru", Locale::En) => "Lungs",
        ("Jantung & otak", Locale::En) => "Heart & brain",
        ("Jantung & ginjal", Locale::En) => "Heart & kidneys",
        ("Tenggorokan", Locale::En) => "Throat",
        ("Hidung", Locale::En) => "Nose",
        ("Lambung", Locale::En) => "Stomach",
        ("Usus", Locale::En) => "Intestines",
        ("Perut", Locale::En) => "Abdomen",
        ("Sendi", Locale::En) => "Joints",
        ("Tulang belakang", Locale::En) => "Spine",
        ("Otot", Locale::En) => "Muscles",
        ("Kulit", Locale::En) => "Skin",
        ("Kandung kemih", Locale::En) => "Bladder",
        ("Ginjal & kandung kemih", Locale::En) => "Kidneys & bladder",
        ("Pankreas & ginjal", Locale::En) => "Pancreas & kidneys",
        ("Metabolisme", Locale::En) => "Metabolism",
        _ => organ,
    }
}

fn condition_name(id: &'static str, locale: Locale) -> &'static str {
    match (id, locale) {
        (_, Locale::Id) => CONDITIONS.iter().find(|c| c.id == id).map(|c| c.name).unwrap_or(id),
        ("influenza", Locale::En) => "Influenza",
        ("common_cold", Locale::En) => "Common cold",
        ("acute_coronary", Locale::En) => "Acute cardiac concern",
        ("gastroenteritis", Locale::En) => "Gastroenteritis",
        ("migraine", Locale::En) => "Migraine",
        ("hypertensive_symptoms", Locale::En) => "High blood pressure symptoms",
        ("anemia", Locale::En) => "Anemia",
        ("anxiety_disorder", Locale::En) => "Anxiety",
        ("uti", Locale::En) => "Urinary tract infection",
        ("muscle_strain", Locale::En) => "Muscle strain",
        ("dehydration", Locale::En) => "Dehydration",
        ("diabetes_concern", Locale::En) => "Possible metabolic / blood-sugar concern",
        ("asthma_like", Locale::En) => "Airway concern",
        _ => id,
    }
}

fn condition_note(id: &'static str, locale: Locale) -> &'static str {
    match (id, locale) {
        (_, Locale::Id) => CONDITIONS.iter().find(|c| c.id == id).map(|c| c.note).unwrap_or(id),
        ("influenza", Locale::En) => "Viral infection; usually improves in 1-2 weeks with rest.",
        ("common_cold", Locale::En) => "A mild cold often resolves on its own within days.",
        ("acute_coronary", Locale::En) => "Chest pain with breathlessness or fainting needs emergency care.",
        ("gastroenteritis", Locale::En) => "Stay hydrated; watch for signs of dehydration.",
        ("migraine", Locale::En) => "Throbbing headache, sometimes with nausea and light sensitivity.",
        ("hypertensive_symptoms", Locale::En) => "High blood pressure often has no symptoms; measure regularly.",
        ("anemia", Locale::En) => "Fatigue, dizziness and mild breathlessness warrant a blood test.",
        ("anxiety_disorder", Locale::En) => "Anxiety with palpitations can ease with relaxation techniques.",
        ("uti", Locale::En) => "Burning urination with increased frequency needs evaluation.",
        ("muscle_strain", Locale::En) => "Rest the sore area, then move it gently.",
        ("dehydration", Locale::En) => "Drink water gradually; watch for severe dizziness or infrequent urination.",
        ("diabetes_concern", Locale::En) => "Excessive thirst and frequent urination warrant a blood-sugar check.",
        ("asthma_like", Locale::En) => "Wheezing and recurring cough warrant a lung-function evaluation.",
        _ => id,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn red_flags_force_an_emergency_recommendation() {
        let assessment = assess(&SymptomInput {
            symptom_ids: vec!["chest_pain".into(), "shortness_of_breath".into()],
            severity: "severe".into(),
            duration_days: 1,
        });
        assert_eq!(assessment.urgency, "emergency");
        assert!(!assessment.red_flags.is_empty());
        assert!(
            assessment
                .possible_conditions
                .iter()
                .any(|item| item.id == "acute_coronary")
        );
    }

    #[test]
    fn mild_overlapping_symptoms_are_screened_for_consultation() {
        let assessment = assess(&SymptomInput {
            symptom_ids: vec!["runny_nose".into(), "sore_throat".into()],
            severity: "mild".into(),
            duration_days: 1,
        });
        assert_eq!(assessment.urgency, "consult_doctor");
        assert!(
            assessment
                .possible_conditions
                .iter()
                .any(|item| item.id == "common_cold")
        );
    }

    #[test]
    fn long_running_symptoms_route_to_a_doctor() {
        let assessment = assess(&SymptomInput {
            symptom_ids: vec!["headache".into(), "fatigue".into()],
            severity: "moderate".into(),
            duration_days: 10,
        });
        assert_eq!(assessment.urgency, "consult_doctor");
    }

    #[test]
    fn symptoms_group_into_body_systems() {
        let assessment = assess(&SymptomInput {
            symptom_ids: vec!["chest_pain".into(), "cough".into()],
            ..Default::default()
        });
        let systems: Vec<&str> = assessment
            .body_systems
            .iter()
            .map(|item| item.system.as_str())
            .collect();
        assert!(systems.contains(&"Kardiovaskular"));
        assert!(systems.contains(&"Pernapasan"));
    }
}
