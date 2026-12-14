//! Bidirectional mappings between the class properties backing a directive's inputs or outputs
//! and the names they are bound by in templates.
//!
//! Port of `@angular/compiler/src/property_mapping.ts`. Upstream's `InputOrOutput` interface is
//! the [`InputOrOutput`] struct; types that extend it (such as the type checker's
//! `TcbInputMapping`) implement [`IsInputOrOutput`], so [`ClassPropertyMapping`] stays generic
//! over them as upstream's `ClassPropertyMapping<T extends InputOrOutput>` is.
//!
//! https://github.com/angular/angular/blob/78b6c53/packages/compiler/src/property_mapping.ts

use indexmap::IndexMap;

/// The name of a class property that backs an input or output declared by a directive or
/// component (upstream `ClassPropertyName`, documentation only).
pub type ClassPropertyName = String;

/// The name by which an input or output of a directive or component is bound in an Angular
/// template (upstream `BindingPropertyName`, documentation only).
pub type BindingPropertyName = String;

/// The fields of upstream's `InputOrOutput` interface, for the types that extend it.
pub trait IsInputOrOutput: Clone {
    /// The name of the JavaScript property on the component or directive instance.
    fn class_property_name(&self) -> &str;
    /// The property name used to bind this input or output in an Angular template.
    fn binding_property_name(&self) -> &str;
    /// Whether the input or output is signal based.
    fn is_signal(&self) -> bool;
}

/// An input or output of a directive that has both a named JavaScript class property on a
/// component or directive class, as well as an Angular template property name used for binding
/// (upstream `InputOrOutput`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InputOrOutput {
    pub class_property_name: ClassPropertyName,
    pub binding_property_name: BindingPropertyName,
    pub is_signal: bool,
}

impl IsInputOrOutput for InputOrOutput {
    fn class_property_name(&self) -> &str {
        &self.class_property_name
    }
    fn binding_property_name(&self) -> &str {
        &self.binding_property_name
    }
    fn is_signal(&self) -> bool {
        self.is_signal
    }
}

/// A value of the object `ClassPropertyMapping.fromMappedObject` reads: either the binding
/// property name alone (the string shorthand) or a full mapping.
#[derive(Debug, Clone)]
pub enum MappedValue<T> {
    BindingPropertyName(BindingPropertyName),
    Mapping(T),
}

/// A mapping of component property and template binding property names, for example containing
/// the inputs of a particular directive or component (upstream `ClassPropertyMapping`).
///
/// A single component property has exactly one input/output annotation (and therefore one binding
/// property name) associated with it, but the same binding property name may be shared across
/// many component property names.
///
/// Allows bidirectional querying of the mapping - looking up all inputs/outputs with a given
/// property name, or mapping from a specific class property to its binding property name.
#[derive(Debug, Clone)]
pub struct ClassPropertyMapping<T: IsInputOrOutput = InputOrOutput> {
    /// Mapping from class property names to the single `InputOrOutput` for that class property.
    forward_map: IndexMap<ClassPropertyName, T>,
    /// Mapping from property names to one or more `InputOrOutput`s which share that name.
    reverse_map: IndexMap<BindingPropertyName, Vec<T>>,
}

impl<T: IsInputOrOutput> Default for ClassPropertyMapping<T> {
    fn default() -> Self {
        Self::empty()
    }
}

impl<T: IsInputOrOutput> ClassPropertyMapping<T> {
    fn new(forward_map: IndexMap<ClassPropertyName, T>) -> Self {
        let reverse_map = reverse_map_from_forward_map(&forward_map);
        Self {
            forward_map,
            reverse_map,
        }
    }

    /// Construct a `ClassPropertyMapping` with no entries.
    pub fn empty() -> Self {
        Self::new(IndexMap::new())
    }

    /// Construct a `ClassPropertyMapping` from the entries of a JS object (in its key order),
    /// mapping class property names to either binding property names or full mappings.
    pub fn from_mapped_object(
        obj: impl IntoIterator<Item = (ClassPropertyName, MappedValue<T>)>,
    ) -> Self
    where
        T: From<InputOrOutput>,
    {
        let mut forward_map = IndexMap::new();
        for (class_property_name, value) in obj {
            let input_or_output = match value {
                MappedValue::BindingPropertyName(binding_property_name) => T::from(InputOrOutput {
                    class_property_name: class_property_name.clone(),
                    binding_property_name,
                    // Inputs/outputs not captured via an explicit `InputOrOutput` mapping
                    // value are always considered non-signal. This is the string shorthand.
                    is_signal: false,
                }),
                MappedValue::Mapping(mapping) => mapping,
            };
            forward_map.insert(class_property_name, input_or_output);
        }
        Self::new(forward_map)
    }

    /// Construct a `ClassPropertyMapping` from full mappings keyed by class property name, in
    /// the given order (`fromMappedObject` over an object holding only full mappings).
    pub fn from_mappings(obj: impl IntoIterator<Item = (ClassPropertyName, T)>) -> Self {
        let mut forward_map = IndexMap::new();
        for (class_property_name, mapping) in obj {
            forward_map.insert(class_property_name, mapping);
        }
        Self::new(forward_map)
    }

    /// Merge two mappings into one, with class properties from `b` taking precedence over class
    /// properties from `a`.
    pub fn merge(a: &Self, b: &Self) -> Self {
        let mut forward_map = a.forward_map.clone();
        for (class_property_name, input_or_output) in &b.forward_map {
            forward_map.insert(class_property_name.clone(), input_or_output.clone());
        }
        Self::new(forward_map)
    }

    /// All class property names mapped in this mapping.
    pub fn class_property_names(&self) -> Vec<&str> {
        self.forward_map.keys().map(String::as_str).collect()
    }

    /// All binding property names mapped in this mapping.
    pub fn property_names(&self) -> Vec<&str> {
        self.reverse_map.keys().map(String::as_str).collect()
    }

    /// Check whether a mapping for the given property name exists.
    pub fn has_binding_property_name(&self, property_name: &str) -> bool {
        self.reverse_map.contains_key(property_name)
    }

    /// Lookup all `InputOrOutput`s that use this `propertyName`.
    pub fn get_by_binding_property_name(&self, property_name: &str) -> Option<&[T]> {
        self.reverse_map.get(property_name).map(Vec::as_slice)
    }

    /// Lookup the `InputOrOutput` associated with a `classPropertyName`.
    pub fn get_by_class_property_name(&self, class_property_name: &str) -> Option<&T> {
        self.forward_map.get(class_property_name)
    }

    /// Convert this mapping to the entries of a JS object which maps each class property directly
    /// to the binding property name associated with it.
    pub fn to_direct_mapped_object(&self) -> Vec<(&str, &str)> {
        self.forward_map
            .iter()
            .map(|(class_property_name, io)| {
                (class_property_name.as_str(), io.binding_property_name())
            })
            .collect()
    }

    /// Convert this mapping to the entries of a JS object which maps each class property to the
    /// transformed mapping.
    pub fn to_joint_mapped_object<O>(&self, transform: impl Fn(&T) -> O) -> Vec<(&str, O)> {
        self.forward_map
            .iter()
            .map(|(class_property_name, io)| (class_property_name.as_str(), transform(io)))
            .collect()
    }

    /// The mappings, in class property insertion order (upstream's iterator protocol).
    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.forward_map.values()
    }

    pub fn len(&self) -> usize {
        self.forward_map.len()
    }

    pub fn is_empty(&self) -> bool {
        self.forward_map.is_empty()
    }
}

impl<'m, T: IsInputOrOutput> IntoIterator for &'m ClassPropertyMapping<T> {
    type Item = &'m T;
    type IntoIter = indexmap::map::Values<'m, ClassPropertyName, T>;

    fn into_iter(self) -> Self::IntoIter {
        self.forward_map.values()
    }
}

fn reverse_map_from_forward_map<T: IsInputOrOutput>(
    forward_map: &IndexMap<ClassPropertyName, T>,
) -> IndexMap<BindingPropertyName, Vec<T>> {
    let mut reverse_map: IndexMap<BindingPropertyName, Vec<T>> = IndexMap::new();
    for input_or_output in forward_map.values() {
        reverse_map
            .entry(input_or_output.binding_property_name().to_string())
            .or_default()
            .push(input_or_output.clone());
    }
    reverse_map
}

#[cfg(test)]
mod tests {
    use super::*;

    fn io(class: &str, binding: &str) -> InputOrOutput {
        InputOrOutput {
            class_property_name: class.into(),
            binding_property_name: binding.into(),
            is_signal: false,
        }
    }

    #[test]
    fn reverse_map_groups_shared_binding_names() {
        let mapping = ClassPropertyMapping::from_mappings([
            ("a".to_string(), io("a", "x")),
            ("b".to_string(), io("b", "x")),
            ("c".to_string(), io("c", "c")),
        ]);
        assert_eq!(mapping.property_names(), vec!["x", "c"]);
        assert_eq!(mapping.get_by_binding_property_name("x").unwrap().len(), 2);
        assert!(mapping.has_binding_property_name("c"));
        assert!(!mapping.has_binding_property_name("a"));
        assert_eq!(
            mapping
                .get_by_class_property_name("b")
                .unwrap()
                .binding_property_name,
            "x"
        );
    }

    #[test]
    fn merge_prefers_b() {
        let a = ClassPropertyMapping::from_mappings([("a".to_string(), io("a", "x"))]);
        let b = ClassPropertyMapping::from_mappings([("a".to_string(), io("a", "y"))]);
        let merged = ClassPropertyMapping::merge(&a, &b);
        assert_eq!(merged.property_names(), vec!["y"]);
    }

    #[test]
    fn from_mapped_object_string_shorthand_is_not_signal() {
        let mapping: ClassPropertyMapping = ClassPropertyMapping::from_mapped_object([(
            "a".to_string(),
            MappedValue::BindingPropertyName("alias".to_string()),
        )]);
        let a = mapping.get_by_class_property_name("a").unwrap();
        assert_eq!(a.binding_property_name, "alias");
        assert!(!a.is_signal);
    }
}
