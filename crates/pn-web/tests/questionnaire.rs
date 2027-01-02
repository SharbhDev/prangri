//! Native form submission keys for questionnaire answers.

use pn_web::render_kit_questionnaire;

fn answer_names(html: &str) -> Vec<&str> {
    html.split("<input ")
        .skip(1)
        .filter_map(|input| {
            let (attributes, _) = input.split_once('>')?;
            let (_, value) = attributes.split_once("name=\"")?;
            value.split_once('"').map(|(name, _)| name)
        })
        .collect()
}

#[test]
fn repeated_prompts_keep_distinct_names_across_renders() {
    for questions in [["Name", "Name"], ["First", "Last"]] {
        let form = render_kit_questionnaire("Registration", &questions);
        assert_eq!(answer_names(&form), ["answer_0", "answer_1"]);
    }
}

#[test]
fn only_visible_questions_have_submission_keys() {
    let form = render_kit_questionnaire("Survey", &["Rating"; 17]);
    assert_eq!(form.matches("<input ").count(), 16);
    let expected: Vec<_> = (0..16).map(|index| format!("answer_{index}")).collect();
    assert_eq!(answer_names(&form), expected);
    assert!(!render_kit_questionnaire("Empty", &[]).contains("<input"));
}
