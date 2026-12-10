//! AutoCAD rebuilds the spatial and layer index caches: a DXF one is
//! discarded and a DWG spatial index without its acceleration data crashes it
//! (INDEXCTL=3), so neither writer writes them.
use acadrust::objects::{
    ClassObject, ClassObjectData, DataObject, DataObjectData, LayerIndex, ObjectType, SpatialIndex,
};
use acadrust::types::DxfVersion;
use acadrust::{CadDocument, DwgReader, DwgWriter, DxfReader, DxfWriter};
use std::io::Cursor;

fn caches(doc: &CadDocument) -> usize {
    doc.objects
        .values()
        .filter(|o| {
            matches!(
                o,
                ObjectType::ClassObject(ClassObject {
                    data: ClassObjectData::SpatialIndex(_),
                    ..
                }) | ObjectType::DataObject(DataObject {
                    data: DataObjectData::LayerIndex(_),
                    ..
                })
            )
        })
        .count()
}

#[test]
fn spatial_and_layer_index_are_not_written() {
    let mut doc = CadDocument::with_version(DxfVersion::AC1032);
    let model = doc.block_records.get("*Model_Space").unwrap().handle;
    for object in [
        ObjectType::ClassObject(ClassObject {
            handle: doc.allocate_handle(),
            owner: model,
            data: ClassObjectData::SpatialIndex(SpatialIndex::default()),
            ..Default::default()
        }),
        ObjectType::DataObject(DataObject {
            handle: doc.allocate_handle(),
            owner: model,
            data: DataObjectData::LayerIndex(LayerIndex::default()),
            ..Default::default()
        }),
    ] {
        let handle = match &object {
            ObjectType::ClassObject(o) => o.handle,
            ObjectType::DataObject(o) => o.handle,
            _ => unreachable!(),
        };
        doc.objects.insert(handle, object);
    }
    assert_eq!(caches(&doc), 2);
    let dxf = DxfWriter::new(&doc).write_to_vec().unwrap();
    let read = DxfReader::from_reader(Cursor::new(dxf)).unwrap().read().unwrap();
    assert_eq!(caches(&read), 0, "DXF");
    let dwg = DwgWriter::write_to_vec(&doc).unwrap();
    let read = DwgReader::from_stream(Cursor::new(dwg)).read().unwrap();
    assert_eq!(caches(&read), 0, "DWG");
}
