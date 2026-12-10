//! A SORTENTSTABLE that lists only some entities of a block keeps the draw
//! order on write: the unlisted entities draw by their own handle, below a
//! listed one with a higher sort handle.
use acadrust::entities::{EntityType, Line};
use acadrust::objects::{ObjectType, SortEntitiesTable};
use acadrust::types::{DxfVersion, Vector3};
use acadrust::{CadDocument, DxfReader, DxfWriter, Handle};
use std::io::Cursor;

#[test]
fn unlisted_entities_stay_below_a_listed_front_entity() {
    let mut doc = CadDocument::with_version(DxfVersion::AC1032);
    let mut line = |y: f64| {
        doc.add_entity(EntityType::Line(Line::from_points(
            Vector3::new(0.0, y, 0.0),
            Vector3::new(10.0, y, 0.0),
        )))
        .unwrap()
    };
    let (a, b, c) = (line(0.0), line(1.0), line(2.0));
    let model = doc.block_records.get("*Model_Space").unwrap().handle;
    let mut table = SortEntitiesTable::for_block(model);
    table.handle = doc.allocate_handle();
    table.owner_handle = doc.ensure_extension_dictionary(model);
    table.add_entry(a, Handle::new(0x7FFF0)); // A to the front
    doc.objects
        .insert(table.handle, ObjectType::SortEntitiesTable(table));
    let bytes = DxfWriter::new(&doc).write_to_vec().unwrap();
    let read = DxfReader::from_reader(Cursor::new(bytes)).unwrap().read().unwrap();
    let order: Vec<Handle> = read
        .objects
        .values()
        .find_map(|o| match o {
            ObjectType::SortEntitiesTable(t) => Some(t),
            _ => None,
        })
        .unwrap()
        .sorted_entries()
        .iter()
        .map(|e| e.entity_handle)
        .collect();
    assert_eq!(order, [b, c, a]);
}
