//! Where a point of a view lands on its sheet, upright and turned both ways.

use rvt::research::views::Viewport;

fn viewport(orientation: Option<i64>) -> Viewport {
    Viewport {
        id: 1,
        sheet_id: Some(2),
        view_id: Some(3),
        detail_number: String::new(),
        offset: Some([10.0, 20.0, 0.0]),
        scale: Some(0.5),
        orientation,
        label_origin: None,
        label_length: None,
        center: None,
        crop: None,
        title_visible: None,
        extension_line: None,
        title_family: None,
    }
}

#[test]
fn a_turned_viewport_turns_the_view_about_its_origin() {
    let lands = |orientation| viewport(Some(orientation)).on_sheet([4.0, 2.0]);
    assert_eq!(lands(0), Some([12.0, 21.0]), "upright");
    assert_eq!(lands(1), Some([11.0, 18.0]), "clockwise");
    assert_eq!(lands(2), Some([9.0, 22.0]), "counterclockwise");
    assert_eq!(lands(3), None, "unknown orientation");
    assert_eq!(viewport(None).on_sheet([4.0, 2.0]), None);
}
