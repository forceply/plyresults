use plyresults::{
    parse_sheet_auto, parse_standings_sheet, parse_xlsx_auto, parse_xlsx_standings, read_xlsx_sheet,
};
use serde_json::Value;

#[test]
fn all_admitted_standings_preserve_borrowed_contract() {
    let manifest: Value =
        serde_json::from_str(include_str!("../fixtures/admitted/manifest.json")).unwrap();
    for entry in manifest["fixtures"].as_array().unwrap() {
        if entry["op"] != "standings" || entry["expect_ok"] != true {
            continue;
        }
        let name = entry["name"].as_str().unwrap();
        let bytes = std::fs::read(format!("fixtures/admitted/{name}")).unwrap();
        let grid = read_xlsx_sheet(&bytes).unwrap();
        assert_eq!(
            parse_xlsx_standings(&bytes).unwrap(),
            parse_standings_sheet(&grid).unwrap(),
            "{name}"
        );
        assert_eq!(
            parse_xlsx_auto(&bytes).unwrap(),
            parse_sheet_auto(&grid).unwrap(),
            "{name}"
        );
    }
}
