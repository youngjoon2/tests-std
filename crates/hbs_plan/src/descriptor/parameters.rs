use hbs_bench::ParamSchema;
use hbs_catalog::{Param, read_setting_value, read_type_word, read_typed_range, read_typed_value};
use hbs_schema::{TreeKind, UnitTable, Value, ValueType};

use super::check::Check;

impl Check {
    pub(super) fn parameters(
        &mut self,
        schemas: &[ParamSchema],
        units: &UnitTable,
        setting: bool,
    ) -> Vec<Param> {
        let mut params: Vec<Param> = Vec::new();
        for schema in schemas {
            if params.iter().any(|param| param.name == schema.name) {
                self.bad(
                    schema.type_word.range,
                    hbs_schema::human_text!("duplicate parameter name", "중복 매개변수 이름"),
                );
                continue;
            }
            let value_type = match read_type_word(&schema.type_word.value, units) {
                Ok(value) => value,
                Err(kind) => {
                    self.bad(
                        schema.type_word.range,
                        hbs_schema::human_text!("{0}", "{0}", kind.as_str()),
                    );
                    continue;
                }
            };
            let range = match schema
                .range
                .as_ref()
                .map(|value| read_typed_range(&value.value, &value_type, units))
                .transpose()
            {
                Ok(value) => value,
                Err(kind) => {
                    if let Some(value) = &schema.range {
                        self.bad(
                            value.range,
                            hbs_schema::human_text!("{0}", "{0}", kind.as_str()),
                        );
                    }
                    continue;
                }
            };
            let reader = if setting {
                read_setting_value
            } else {
                read_typed_value
            };
            let default = match schema
                .default
                .as_ref()
                .map(|value| reader(&TreeKind::Text(value.value.clone()), &value_type, units))
                .transpose()
            {
                Ok(value) => value,
                Err(kind) => {
                    if let Some(value) = &schema.default {
                        self.bad(
                            value.range,
                            hbs_schema::human_text!("{0}", "{0}", kind.as_str()),
                        );
                    }
                    continue;
                }
            };
            if let (Some(default), Some((low, high))) = (&default, &range)
                && crate::value::range_fault(default, low, high).is_some()
            {
                if let Some(value) = &schema.default {
                    self.bad(
                        value.range,
                        hbs_schema::human_text!(
                            "default is outside declared range",
                            "기본값이 선언 범위를 벗어남"
                        ),
                    );
                }
                continue;
            }
            params.push(Param {
                name: schema.name.clone(),
                value_type,
                limit: None,
                required: default.is_none(),
                default,
                primary: false,
                range,
                filter: None,
                help: None,
            });
        }
        params
    }
}

pub(super) fn fits(value: &Value, kind: &ValueType) -> bool {
    match (value, kind) {
        (Value::Quantity(value), ValueType::Quantity(dimension)) => {
            value.unit.dimension == *dimension
        }
        (Value::Word(value), ValueType::Enum(words)) => words.contains(value),
        (Value::Int(_), ValueType::Int)
        | (Value::Bool(_), ValueType::Bool)
        | (Value::Text(_), ValueType::Text)
        | (Value::Bytes(_), ValueType::Bytes)
        | (Value::Address(_), ValueType::Address)
        | (Value::Path(_), ValueType::Path | ValueType::Image)
        | (Value::Role(_), ValueType::Role(_))
        | (Value::Unit(_), ValueType::Unit) => true,
        _ => false,
    }
}
