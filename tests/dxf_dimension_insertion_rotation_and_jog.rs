//! DXF group 54 (insertion rotation of aligned/linear dimensions) and the
//! jogged dimension's group 13 (override centre) / 14 (jog point) survive a
//! DXF write and read, in AutoCAD's order.

use acadrust::entities::{Dimension, DimensionAligned, DimensionLargeRadial, EntityType};
use acadrust::types::{DxfVersion, Vector3};
use acadrust::{CadDocument, DxfReader, DxfWriter};
use std::io::Cursor;

fn pairs(bytes: &[u8]) -> Vec<(String, String)> {
    let lines: Vec<String> = String::from_utf8_lossy(bytes).lines().map(|l| l.trim().to_string()).collect();
    lines.chunks(2).filter(|c| c.len() == 2).map(|c| (c[0].clone(), c[1].clone())).collect()
}

/// A jogged dimension's context leaf is written with AutoCAD's class name, its radius point (11) under the radial marker,
/// then the large marker before 12 and 13.
#[test]
fn jogged_context_layout_is_autocads() {
    use acadrust::objects::{DimContext, DimSubtype, ObjectContextData, ObjectContextKind, ObjectType};
    use acadrust::types::Vector2;
    let mut doc = CadDocument::with_version(DxfVersion::AC1032);
    let v = |x| Vector3::new(x, 0.0, 0.0);
    let dim = DimContext {
        def_pt: Vector2::new(0.0, 0.0),
        is_def_textloc: false,
        text_rotation: 0.0,
        block: acadrust::Handle::NULL,
        b293: false,
        dimtofl: false,
        dimosxd: false,
        dimatfit: false,
        dimtix: false,
        dimtmove: false,
        override_code: 0,
        has_arrow2: false,
        flip_arrow2: false,
        flip_arrow1: false,
        subtype: DimSubtype::RadialLarge { first_arc_pt: v(11.0), ovr_center: v(12.0), jog_point: v(13.0) },
    };
    let handle = doc.allocate_handle();
    let leaf = ObjectContextData {
        handle,
        owner_handle: acadrust::Handle::NULL,
        reactors: Vec::new(),
        xdictionary_handle: None,
        class_version: 4,
        has_file_to_extension_dictionary: false,
        uses_legacy_mleader_context_base: false,
        is_default: false,
        scale: acadrust::Handle::NULL,
        kind: ObjectContextKind::Dim(dim),
    };
    doc.objects.insert(handle, ObjectType::ObjectContextData(Box::new(leaf)));
    let text = pairs(&DxfWriter::new(&doc).write_to_vec().unwrap());
    let leaf = text.iter().position(|p| p.0 == "0" && p.1 == "ACDB_RADIMLRGOBJECTCONTEXTDATA_CLASS").unwrap();
    let end = leaf + text[leaf + 1..].iter().position(|p| p.0 == "0").unwrap();
    let marks: Vec<&str> = text[leaf..=end].iter().filter(|p| p.0 == "100" || p.0 == "11" || p.0 == "12" || p.0 == "13").map(|p| p.0.as_str()).collect();
    let radial = text[leaf..=end].iter().position(|p| p.1 == "AcDbRadialDimensionObjectContextData").unwrap();
    let large = text[leaf..=end].iter().position(|p| p.1 == "AcDbRadialDimensionLargeObjectContextData").unwrap();
    assert!(radial < large, "{marks:?}");
    let at = |code: &str| text[leaf..=end].iter().position(|p| p.0 == code).unwrap();
    assert!(radial < at("11") && at("11") < large && large < at("12") && at("12") < at("13"), "{marks:?}");
}

#[test]
fn insertion_rotation_and_jog_points_survive_dxf() {
    let mut doc = CadDocument::with_version(DxfVersion::AC1032);
    let mut aligned = DimensionAligned::new(Vector3::ZERO, Vector3::new(10.0, 0.0, 0.0));
    aligned.base.insertion_rotation = 0.5;
    let mut jogged = DimensionLargeRadial::default();
    jogged.override_center = Vector3::new(1.0, 2.0, 0.0);
    jogged.jog_point = Vector3::new(3.0, 4.0, 0.0);
    jogged.chord_point = Vector3::new(10.0, 0.0, 0.0);
    let a = doc
        .add_entity(EntityType::Dimension(Box::new(Dimension::Aligned(aligned))))
        .unwrap();
    let j = doc
        .add_entity(EntityType::Dimension(Box::new(Dimension::LargeRadial(jogged))))
        .unwrap();
    let bytes = DxfWriter::new(&doc).write_to_vec().unwrap();
    let text = pairs(&bytes);
    // AutoCAD's order: 13 (override centre) follows the subclass marker, 54 comes before the style (3)
    let at = text.iter().position(|p| p.0 == "100" && p.1 == "AcDbRadialDimensionLarge").unwrap();
    assert_eq!((text[at + 1].0.as_str(), text[at + 1].1.as_str()), ("13", "1.0"));
    let rot = text.iter().position(|p| p.0 == "54").unwrap();
    assert!(text[rot..].iter().take(4).any(|p| p.0 == "3"), "54 before the style");
    assert!(text[..rot].iter().rev().take(40).any(|p| p.0 == "75"), "54 after 75");
    let back = DxfReader::from_reader(Cursor::new(bytes)).unwrap().read().unwrap();
    match back.get_entity(a) {
        Some(EntityType::Dimension(d)) => {
            assert!((d.base().insertion_rotation - 0.5).abs() < 1e-9, "{d:?}")
        }
        other => panic!("dimension lost: {other:?}"),
    }
    match back.get_entity(j) {
        Some(EntityType::Dimension(d)) => match d.as_ref() {
            Dimension::LargeRadial(l) => {
                assert_eq!(l.override_center, Vector3::new(1.0, 2.0, 0.0));
                assert_eq!(l.jog_point, Vector3::new(3.0, 4.0, 0.0));
            }
            other => panic!("not jogged: {other:?}"),
        },
        other => panic!("dimension lost: {other:?}"),
    }
}
