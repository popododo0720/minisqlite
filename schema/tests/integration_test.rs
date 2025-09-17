use schema::{DataType, Value, TableSchema, Column, Record};

#[test]
fn test_data_type_operations() {
    let dt = DataType::Integer;
    assert_eq!(dt.to_string(), "INTEGER");
    assert_eq!(dt.type_id(), 1);
    
    let restored = DataType::from_type_id(1).unwrap();
    assert_eq!(dt, restored);
}

#[test]
fn test_value_serialization() {
    let value = Value::Integer(123);
    let bytes = value.serialize();
    let (restored, _) = Value::deserialize(&bytes).unwrap();
    assert_eq!(value, restored);
}

#[test]
fn test_table_schema_creation() {
    let schema = TableSchema::new("users".to_string())
        .add_column(
            Column::new("id".to_string(), DataType::Integer).primary_key()
        )
        .add_column(
            Column::new("name".to_string(), DataType::Text).not_null()
        );
    
    assert_eq!(schema.name, "users");
    assert_eq!(schema.column_count(), 2);
    
    let pk = schema.primary_key_column().unwrap();
    assert_eq!(pk.name, "id");
    assert!(pk.is_primary_key);
}

#[test]
fn test_record_with_schema() {
    let schema = TableSchema::new("test".to_string())
        .add_column(Column::new("id".to_string(), DataType::Integer))
        .add_column(Column::new("name".to_string(), DataType::Text));
    
    let record = Record::new(vec![
        Value::Integer(1),
        Value::Text("Alice".to_string()),
    ]);
    
    // 스키마 검증
    assert!(record.validate_against_schema(&schema).is_ok());
    
    // 직렬화/역직렬화
    let bytes = record.serialize();
    let restored = Record::deserialize(&bytes).unwrap();
    assert_eq!(record.values.len(), restored.values.len());
}