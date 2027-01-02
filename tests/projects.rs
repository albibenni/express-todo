use express_todo::projects::project_query;

#[test]
fn project_queries_follow_the_caret_without_matching_embedded_hashtags() {
    let title = "Réviser #wor notes 2d";
    let caret = title.find(" notes").unwrap();
    let query = project_query(title, caret).unwrap();
    assert_eq!(query.text, "wor");
    assert_eq!(&title[query.range], "#wor");
    assert!(project_query("C# code", 2).is_none());
    assert!(project_query(title, 1).is_none());
    assert_eq!(project_query("Task #", 6).unwrap().text, "");
}

#[test]
fn accepting_a_project_preserves_other_title_text_and_unicode_caret_position() {
    let names = vec![
        "Inbox".into(),
        "Work".into(),
        "Homework".into(),
        "Research notes".into(),
    ];
    let title = "Réviser #Wo notes 2d";
    let query = project_query(title, title.find(" notes").unwrap()).unwrap();
    assert_eq!(query.matches(&names), vec![1, 2]);
    assert_eq!(query.accept(title), ("Réviser notes 2d".into(), 9));
    assert_eq!(
        project_query("#res Task", 4).unwrap().matches(&names),
        vec![3]
    );
    assert_eq!(
        project_query("Task #wo", 8).unwrap().accept("Task #wo"),
        ("Task".into(), 4)
    );
    assert!(
        project_query("Task #missing", 13)
            .unwrap()
            .matches(&names)
            .is_empty()
    );
    assert!(project_query("é #work", 1).is_none());
}
