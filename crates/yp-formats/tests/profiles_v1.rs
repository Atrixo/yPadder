use yp_formats::native::{from_toml, to_toml};
use yp_model::ids::{control_id, output_id};

#[test]
fn profiles_saved_with_1_0_keep_every_control_and_output() {
    for source in [
        include_str!("v1/desktop.toml"),
        include_str!("v1/factorio.toml"),
        include_str!("v1/minecraft-java-edition.toml"),
    ] {
        let (mapping, warnings) = from_toml(source).unwrap();
        assert!(warnings.is_empty());
        let data: toml::Value = toml::from_str(source).unwrap();
        let rows = data["binding"].as_array().unwrap();
        assert_eq!(rows.len(), mapping.bindings.len());
        for row in rows {
            let id = row["control"].as_str().unwrap();
            let b = mapping
                .bindings
                .iter()
                .find(|b| control_id(b.control) == id)
                .unwrap();
            let expected: Vec<_> = row["outputs"]
                .as_array()
                .unwrap()
                .iter()
                .map(|value| value.as_str().unwrap())
                .collect();
            assert_eq!(
                b.outputs.iter().copied().map(output_id).collect::<Vec<_>>(),
                expected
            );
        }
        let (saved, warnings) = from_toml(&to_toml(&mapping)).unwrap();
        assert_eq!(mapping, saved);
        assert!(warnings.is_empty());
    }
}
