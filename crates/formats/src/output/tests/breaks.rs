// SPDX-License-Identifier: MIT OR Apache-2.0
//! What a change to a schema breaks for an older reader: each kind of 3.3, planted in the committed schema of an output.

use serde_json::{Value, json};

use crate::{
    DESCRIPTION_SCHEMA, MIGRATION_SCHEMA, OUTPUT_SCHEMA, breaks, description_schema, output_schema,
};

/// Returns the committed schema of an output, as its file holds it.
fn committed() -> Value {
    serde_json::from_str(OUTPUT_SCHEMA).unwrap()
}

/// Returns the breaks of the committed schema of an output changed by `plant`.
fn planted(plant: impl FnOnce(&mut Value)) -> Vec<String> {
    let mut now = committed();
    plant(&mut now);
    breaks(&committed(), &now)
}

/// Returns the object at `pointer` of `schema`, to plant a change in.
fn at<'a>(schema: &'a mut Value, pointer: &str) -> &'a mut serde_json::Map<String, Value> {
    schema
        .pointer_mut(pointer)
        .and_then(Value::as_object_mut)
        .unwrap()
}

/// A schema that the code states as it is committed breaks no reader.
///
/// Scenario: the committed schema of an output and that of a description are each judged against the schema that the code states, which is the same.
///
/// Expected behavior:
/// - neither gives a break.
#[test]
fn a_schema_as_committed_breaks_no_reader() {
    let output: Value = serde_json::from_str(OUTPUT_SCHEMA).unwrap();
    let description: Value = serde_json::from_str(DESCRIPTION_SCHEMA).unwrap();

    assert_eq!(
        (
            breaks(&output, &output_schema()),
            breaks(&description, &description_schema())
        ),
        (Vec::new(), Vec::new())
    );
}

/// A property removed is a break, named by its place.
///
/// Scenario: `args` is removed from the `properties` of the result, `#/$defs/Result`, and left in its `required`.
///
/// Expected behavior:
/// - the one break is `` the property `args` of `#/$defs/Result` is removed ``.
#[test]
fn a_property_removed_is_a_break_named_by_its_place() {
    let found = planted(|now| {
        at(now, "/$defs/Result/properties").remove("args");
    });

    assert_eq!(
        found,
        ["the property `args` of `#/$defs/Result` is removed"]
    );
}

/// A definition removed is a break, since a reader's types may be made from it.
///
/// Scenario: `NextAction` is removed from the `$defs` of the root, and every `$ref` to it is left as it was.
///
/// Expected behavior:
/// - the one break is `` the definition `NextAction` of `#` is removed ``.
#[test]
fn a_definition_removed_is_a_break() {
    let found = planted(|now| {
        at(now, "/$defs").remove("NextAction");
    });

    assert_eq!(found, ["the definition `NextAction` of `#` is removed"]);
}

/// A field that was always present, made optional, is a break.
///
/// Scenario: `args` is taken out of the result's `required`, and its property is kept.
///
/// Expected behavior:
/// - the one break is `` `#/$defs/Result` no longer requires `args` ``.
#[test]
fn a_field_that_was_always_present_made_optional_is_a_break() {
    let found = planted(|now| {
        at(now, "/$defs/Result")["required"] =
            json!(["format_version", "ok", "command", "result", "next_actions"]);
    });

    assert_eq!(found, ["`#/$defs/Result` no longer requires `args`"]);
}

/// A type that admits a type the committed one does not, or no type where one stood, is a break.
///
/// Scenario: the `type` of the result's `args`, `object`, is planted in turn as `string`, as `object` or `null`, and removed; then a stand-in schema of type `integer` is given `number`.
///
/// Expected behavior:
/// - `string` is `` the type of `#/$defs/Result/properties/args` admits `string`, which the committed schema does not ``;
/// - `object` or `null` is the same break for `null` alone;
/// - the type removed is `` `#/$defs/Result/properties/args` no longer states its type ``;
/// - `number` where `integer` stood is `` the type of `#` admits `number`, which the committed schema does not ``.
#[test]
fn a_type_that_admits_another_or_none_is_a_break() {
    let typed = |given: Option<Value>| {
        planted(|now| {
            let args = at(now, "/$defs/Result/properties/args");
            match given {
                Some(given) => args.insert("type".to_owned(), given),
                None => args.remove("type"),
            };
        })
    };
    let admits = |name: &str| {
        format!(
            "the type of `#/$defs/Result/properties/args` admits `{name}`, which the committed schema does not"
        )
    };

    assert_eq!(typed(Some(json!("string"))), [admits("string")]);
    assert_eq!(typed(Some(json!(["object", "null"]))), [admits("null")]);
    assert_eq!(
        typed(None),
        ["`#/$defs/Result/properties/args` no longer states its type"]
    );
    assert_eq!(
        breaks(&json!({ "type": "integer" }), &json!({ "type": "number" })),
        ["the type of `#` admits `number`, which the committed schema does not"]
    );
}

/// A value dropped from an `enum`, one added to a closed set, or the `enum` removed, is a break, and an `enum` that no set of 3.4 closes may grow.
///
/// Scenario: the `enum` of a refusal's code, `#/$defs/Error/properties/code`, a set that 3.4 closes, is planted in turn without `transient`, with `planted` after the six codes, and removed; then the effects of a leaf in the committed schema of a description gain `network`.
///
/// Expected behavior:
/// - the value dropped is `` `#/$defs/Error/properties/code` no longer admits `"transient"` ``;
/// - the value added is `` `#/$defs/Error/properties/code` admits `"planted"`, outside the closed set that the committed schema lists ``;
/// - the `enum` removed is `` `#/$defs/Error/properties/code` no longer lists the values that it admits ``;
/// - the effect added gives no break.
#[test]
fn a_value_dropped_from_an_enum_or_added_to_a_closed_set_is_a_break_and_another_enum_may_grow() {
    let codes = |given: Option<Value>| {
        planted(|now| {
            let code = at(now, "/$defs/Error/properties/code");
            match given {
                Some(given) => code.insert("enum".to_owned(), given),
                None => code.remove("enum"),
            };
        })
    };
    let six = [
        "generic",
        "usage",
        "not_found",
        "refused",
        "invalid_input",
        "transient",
    ];

    assert_eq!(
        codes(Some(json!(six[..5]))),
        ["`#/$defs/Error/properties/code` no longer admits `\"transient\"`"]
    );
    assert_eq!(
        codes(Some(json!([six.as_slice(), &["planted"]].concat()))),
        [
            "`#/$defs/Error/properties/code` admits `\"planted\"`, outside the closed set that the committed schema lists"
        ]
    );
    let description: Value = serde_json::from_str(DESCRIPTION_SCHEMA).unwrap();
    let mut grown = description.clone();
    grown["$defs"]["Leaf"]["properties"]["effect"]["enum"] =
        json!(["read", "write", "destructive", "network"]);

    assert_eq!(
        codes(None),
        ["`#/$defs/Error/properties/code` no longer lists the values that it admits"]
    );
    assert_eq!(breaks(&description, &grown), Vec::<String>::new());
}

/// The keys that a table may hold are judged as the values of a field are: one added is no break, and one dropped, the list removed or another pattern of them is.
///
/// Scenario: the `propertyNames` of a migration's `causes`, in its committed schema, is planted in turn with `planted` after the causes, without `left_out`, and removed; then a stand-in table whose keys meet the pattern `^[a-z]+$` is given the pattern `^[a-y]+$`.
///
/// Expected behavior:
/// - the cause added is no break;
/// - the cause dropped is `` `#/properties/causes/propertyNames` no longer admits `"left_out"` ``;
/// - the list removed is `` the `propertyNames` of `#/properties/causes` is removed ``;
/// - the pattern is `` the `pattern` of `#/propertyNames` is changed ``.
#[test]
fn a_key_added_to_those_of_a_table_breaks_no_reader_and_one_dropped_or_another_pattern_does() {
    let was: Value = serde_json::from_str(MIGRATION_SCHEMA).unwrap();
    let planted = |plant: &dyn Fn(&mut serde_json::Map<String, Value>)| {
        let mut now = was.clone();
        plant(at(&mut now, "/properties/causes"));
        breaks(&was, &now)
    };
    let keys = |causes: &mut serde_json::Map<String, Value>, change: &dyn Fn(&mut Vec<Value>)| {
        change(causes["propertyNames"]["enum"].as_array_mut().unwrap());
    };
    let formed = |pattern: &str| json!({ "propertyNames": { "pattern": pattern } });

    let added = planted(&|causes| keys(causes, &|names| names.push(json!("planted"))));
    let dropped = planted(&|causes| keys(causes, &|names| names.retain(|name| name != "left_out")));
    let removed = planted(&|causes| {
        causes.remove("propertyNames");
    });
    let another = breaks(&formed("^[a-z]+$"), &formed("^[a-y]+$"));

    assert_eq!(added, Vec::<String>::new());
    assert_eq!(
        dropped,
        ["`#/properties/causes/propertyNames` no longer admits `\"left_out\"`"]
    );
    assert_eq!(
        removed,
        ["the `propertyNames` of `#/properties/causes` is removed"]
    );
    assert_eq!(another, ["the `pattern` of `#/propertyNames` is changed"]);
}

/// A constant changed or removed is a break.
///
/// Scenario: the result's `format_version`, the constant `1`, is planted as the constant `2`; then the `const` of the result's `ok`, `true`, is removed.
///
/// Expected behavior:
/// - the constant changed is `` `#/$defs/Result/properties/format_version` is no longer the constant `1` ``;
/// - the constant removed is `` `#/$defs/Result/properties/ok` is no longer the constant `true` ``.
#[test]
fn a_constant_changed_or_removed_is_a_break() {
    let changed = planted(|now| {
        at(now, "/$defs/Result/properties/format_version").insert("const".to_owned(), json!(2));
    });
    let removed = planted(|now| {
        at(now, "/$defs/Result/properties/ok").remove("const");
    });

    assert_eq!(
        changed,
        ["`#/$defs/Result/properties/format_version` is no longer the constant `1`"]
    );
    assert_eq!(
        removed,
        ["`#/$defs/Result/properties/ok` is no longer the constant `true`"]
    );
}

/// A least length lowered or removed is a break, so that a text that was never empty stays so.
///
/// Scenario: the `minLength` of a refusal's `fix`, `1`, is planted as `0`, then removed.
///
/// Expected behavior:
/// - `0` is `` the least length of `#/$defs/Refusal/properties/fix` is 0, below the committed 1 ``;
/// - the length removed is `` `#/$defs/Refusal/properties/fix` no longer states its least length, 1 ``.
#[test]
fn a_least_length_lowered_or_removed_is_a_break() {
    let lowered = planted(|now| {
        at(now, "/$defs/Refusal/properties/fix").insert("minLength".to_owned(), json!(0));
    });
    let removed = planted(|now| {
        at(now, "/$defs/Refusal/properties/fix").remove("minLength");
    });

    assert_eq!(
        lowered,
        ["the least length of `#/$defs/Refusal/properties/fix` is 0, below the committed 1"]
    );
    assert_eq!(
        removed,
        ["`#/$defs/Refusal/properties/fix` no longer states its least length, 1"]
    );
}

/// An alternative added to a `oneOf` is a break, and one removed or the alternatives in another order are none.
///
/// Scenario: the root's `oneOf`, which holds the result and the refusal, is planted in turn with the two in the other order, with a third alternative, the empty schema, and without the refusal.
///
/// Expected behavior:
/// - the other order gives no break;
/// - the third is `` `#` holds the alternative `{}` under `oneOf`, which the committed schema does not ``;
/// - the refusal removed, which narrows what a reader meets, gives no break.
#[test]
fn an_alternative_added_to_a_one_of_is_a_break_and_one_removed_or_another_order_is_none() {
    let alternatives = |plant: fn(&mut Vec<Value>)| {
        planted(|now| {
            if let Some(Value::Array(alternatives)) = now.get_mut("oneOf") {
                plant(alternatives);
            }
        })
    };

    assert_eq!(alternatives(|all| all.reverse()), Vec::<String>::new());
    assert_eq!(
        alternatives(|all| all.push(json!({}))),
        ["`#` holds the alternative `{}` under `oneOf`, which the committed schema does not"]
    );
    assert_eq!(
        alternatives(|all| {
            all.pop();
        }),
        Vec::<String>::new()
    );
}

/// The alternatives are paired by what tells each from the others, and each pair is judged as a schema is.
///
/// Scenario: the committed schema of an output, whose `oneOf` refers to the result and the refusal, is given a `description` beside the result's `$ref`; the committed schema of a description, whose `oneOf` holds an object that requires `tree` and one that requires `leaf`, is given in turn: the two alternatives, each with a `description` and an optional property `note` added; the tree's alternative requiring `forest` in place of `tree`; then a stand-in `oneOf` of two alternatives told apart by the `const` of `kind`, the first of which gives its `size` another type.
///
/// Expected behavior:
/// - the words beside the `$ref`, and the words and the optional property added to the description's alternatives, give no break;
/// - the tree's alternative requiring `forest` is no pair of the committed one, so the new one is an alternative added: `` `#` holds the alternative `{"type":"object","properties":{"forest":{"$ref":"#/$defs/Tree"}},"required":["forest"]}` under `oneOf`, which the committed schema does not ``;
/// - the type changed inside the paired alternative is `` the type of `#/oneOf/0/properties/size` admits `string`, which the committed schema does not ``.
#[test]
fn the_alternatives_are_paired_by_what_tells_each_from_the_others_and_each_pair_is_judged() {
    let description: Value = serde_json::from_str(DESCRIPTION_SCHEMA).unwrap();
    let mut grown = description.clone();
    for alternative in grown["oneOf"].as_array_mut().unwrap() {
        alternative["description"] = json!("One of the two.");
        alternative["properties"]["note"] = json!({ "type": "string" });
    }
    let mut renamed = description.clone();
    renamed["oneOf"][0] = json!({
        "type": "object",
        "properties": { "forest": { "$ref": "#/$defs/Tree" } },
        "required": ["forest"]
    });
    let kinds = |size: &str| {
        json!({ "oneOf": [
            { "properties": { "kind": { "const": "a" }, "size": { "type": size } } },
            { "properties": { "kind": { "const": "b" } } }
        ] })
    };

    let described = planted(|now| {
        now["oneOf"][0]["description"] = json!("The command ran.");
    });

    assert_eq!(
        (described, breaks(&description, &grown)),
        (Vec::<String>::new(), Vec::<String>::new())
    );
    assert_eq!(
        breaks(&description, &renamed),
        [
            "`#` holds the alternative `{\"type\":\"object\",\"properties\":{\"forest\":{\"$ref\":\"#/$defs/Tree\"}},\"required\":[\"forest\"]}` under `oneOf`, which the committed schema does not"
        ]
    );
    assert_eq!(
        breaks(&kinds("integer"), &kinds("string")),
        [
            "the type of `#/oneOf/0/properties/size` admits `string`, which the committed schema does not"
        ]
    );
}

/// A constraint removed from an `allOf` is a break, and one added is none.
///
/// Scenario: a stand-in schema whose `allOf` holds a type and a required name is given in turn without the required name, and with a third constraint, a least number of properties.
///
/// Expected behavior:
/// - the required name removed is `` `#` no longer holds the alternative `{"required":["a"]}` under `allOf` ``;
/// - the constraint added gives no break.
#[test]
fn a_constraint_removed_from_an_all_of_is_a_break_and_one_added_is_none() {
    let was = json!({ "allOf": [{ "type": "object" }, { "required": ["a"] }] });
    let narrower =
        json!({ "allOf": [{ "type": "object" }, { "required": ["a"] }, { "minProperties": 1 }] });

    assert_eq!(
        breaks(&was, &json!({ "allOf": [{ "type": "object" }] })),
        ["`#` no longer holds the alternative `{\"required\":[\"a\"]}` under `allOf`"]
    );
    assert_eq!(breaks(&was, &narrower), Vec::<String>::new());
}

/// Any other keyword changed or removed is a break, as is a schema that is no object changed.
///
/// Scenario: in turn, the `pattern` of a refusal's reason is planted as `^.*$`, the `$ref` of a refusal's `error` names `NextAction`, then is removed, the `items` of the result's `next_actions` are removed, and a stand-in schema `true` is given `false`.
///
/// Expected behavior:
/// - the pattern is `` the `pattern` of `#/$defs/Error/properties/reason` is changed ``;
/// - the reference is `` the `$ref` of `#/$defs/Refusal/properties/error` is changed ``;
/// - the reference removed is `` the `$ref` of `#/$defs/Refusal/properties/error` is removed ``;
/// - the items removed are `` the `items` of `#/$defs/Result/properties/next_actions` is removed ``;
/// - `false` for `true` is `` `#` is not the schema that the committed file states ``.
#[test]
fn any_other_keyword_changed_or_removed_is_a_break() {
    let pattern = planted(|now| {
        at(now, "/$defs/Error/properties/reason").insert("pattern".to_owned(), json!("^.*$"));
    });
    let reference = planted(|now| {
        at(now, "/$defs/Refusal/properties/error")
            .insert("$ref".to_owned(), json!("#/$defs/NextAction"));
    });
    let unreferenced = planted(|now| {
        at(now, "/$defs/Refusal/properties/error").remove("$ref");
    });
    let items = planted(|now| {
        at(now, "/$defs/Result/properties/next_actions").remove("items");
    });

    assert_eq!(
        pattern,
        ["the `pattern` of `#/$defs/Error/properties/reason` is changed"]
    );
    assert_eq!(
        reference,
        ["the `$ref` of `#/$defs/Refusal/properties/error` is changed"]
    );
    assert_eq!(
        unreferenced,
        ["the `$ref` of `#/$defs/Refusal/properties/error` is removed"]
    );
    assert_eq!(
        items,
        ["the `items` of `#/$defs/Result/properties/next_actions` is removed"]
    );
    assert_eq!(
        breaks(&json!(true), &json!(false)),
        ["`#` is not the schema that the committed file states"]
    );
}

/// A place is named as a JSON Pointer, with `~` and `/` escaped in each step.
///
/// Scenario: a stand-in schema whose property `a/b~c` is a text gives it the type `number`.
///
/// Expected behavior:
/// - the one break names the place `#/properties/a~1b~0c`.
#[test]
fn a_place_is_named_as_a_json_pointer_with_its_steps_escaped() {
    let was = json!({ "properties": { "a/b~c": { "type": "string" } } });
    let now = json!({ "properties": { "a/b~c": { "type": "number" } } });

    assert_eq!(
        breaks(&was, &now),
        ["the type of `#/properties/a~1b~0c` admits `number`, which the committed schema does not"]
    );
}

/// An addition, a narrowing or a change of words breaks no reader.
///
/// Scenario: one planted schema adds a property `planted` to the result and to its `required`, a definition `Planted`, a `maxLength` to a refusal's `fix` and raises its `minLength` to 2, an `enum` to a refusal's `message`, and words the root's `title` and `description` otherwise; then a stand-in schema of type `number` is given `integer`.
///
/// Expected behavior:
/// - the planted schema gives no break;
/// - `integer` where `number` stood gives no break.
#[test]
fn an_addition_a_narrowing_or_a_change_of_words_breaks_no_reader() {
    let found = planted(|now| {
        let result = at(now, "/$defs/Result");
        result["properties"]["planted"] = json!({ "type": "string" });
        if let Some(Value::Array(required)) = result.get_mut("required") {
            required.push(json!("planted"));
        }
        at(now, "/$defs").insert("Planted".to_owned(), json!({ "type": "object" }));
        let fix = at(now, "/$defs/Refusal/properties/fix");
        fix.insert("maxLength".to_owned(), json!(4096));
        fix.insert("minLength".to_owned(), json!(2));
        at(now, "/$defs/Error/properties/message").insert("enum".to_owned(), json!(["planted"]));
        let root = at(now, "");
        root.insert("title".to_owned(), json!("Planted"));
        root.insert("description".to_owned(), json!("Worded otherwise."));
    });

    assert_eq!(found, Vec::<String>::new());
    assert_eq!(
        breaks(&json!({ "type": "number" }), &json!({ "type": "integer" })),
        Vec::<String>::new()
    );
}
