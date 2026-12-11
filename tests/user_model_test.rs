use app::models::{User, UserInput};

#[test]
fn full_name_is_built_from_parts() {
    let name = User::build_full_name("Anugerah", Some("Ahmad"), "Fachrurrochim");
    assert_eq!(name, "Anugerah Ahmad Fachrurrochim");
}

#[test]
fn completion_percent_counts_required_fields() {
    let input = UserInput {
        first_name: "A".into(),
        last_name: "B".into(),
        username: Some("ab".into()),
        gender: Some("male".into()),
        height_cm: Some(170.0),
        weight_kg: Some(65.0),
        activity_level: Some("moderate".into()),
        goal: Some("maintain".into()),
        ..Default::default()
    };
    assert_eq!(User::completion_percent(&input), 100);
}
