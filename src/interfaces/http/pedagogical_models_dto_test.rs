use crate::interfaces::http::pedagogical_models_dto::{
    CreatePedagogicalModelDto, PedagogicalModelListParams,
};

#[test]
fn pedagogical_model_dto_normalizes_and_validates_fields() {
    let command = CreatePedagogicalModelDto {
        code: " addie_test ".to_string(),
        name: " Test model ".to_string(),
    }
    .into_command()
    .unwrap();
    assert_eq!(command.code, "ADDIE_TEST");
    assert_eq!(command.name, "Test model");

    assert!(
        CreatePedagogicalModelDto {
            code: "invalid code".to_string(),
            name: "Model".to_string(),
        }
        .into_command()
        .is_err()
    );
}

#[test]
fn pedagogical_model_list_params_force_active_for_teacher() {
    let query = PedagogicalModelListParams {
        active: Some(false),
        search: Some(" addie ".to_string()),
        limit: None,
        offset: None,
    }
    .into_query(true)
    .unwrap();
    assert_eq!(query.active, Some(true));
    assert_eq!(query.search.as_deref(), Some("addie"));
    assert_eq!(query.limit, 20);
    assert_eq!(query.offset, 0);
}
