//! The namespace imports a compiled file references: a port of the TS pipeline's
//! `ExpressionPrinter` bookkeeping (`src/output_ast_printer.ts`), which the processor shares
//! across every class of a file.
//!
//! Each module an emitted reference points into is bound to a generated namespace alias the
//! first time a reference to it is printed (`i1`, `i2`, ... — `i0` is `@angular/core`), moved to
//! `iN_1`, `iN_2`, ... when the file already binds that name, and the aliases are emitted as
//! `import * as iN from '<module>';` statements at the top of the file.

use std::collections::HashSet;

/// Port of `allocateNamespaceAlias` (`src/output_ast_printer.ts`): names namespace import
/// `index` as `i<index>`, moved to the first free `i<index>_<k>` when `conflicts` already uses
/// that name, like ngtsc's `ImportManager` does with the helper from
/// `createGenerateUniqueIdentifierHelper` (`translator/src/import_manager/`).
pub fn allocate_namespace_alias(index: usize, conflicts: &HashSet<String>) -> String {
    let base_name = format!("i{index}");
    let mut name = base_name.clone();
    let mut counter = 1;
    while conflicts.contains(&name) {
        name = format!("{base_name}_{counter}");
        counter += 1;
    }
    name
}

/// Port of `ExpressionPrinter`'s module-to-namespace map.
#[derive(Debug, Clone)]
pub struct ImportManager {
    /// `moduleToNamespace`, in insertion order (a `Map` in the original).
    module_to_namespace: Vec<(String, String)>,
    /// `sideEffectImports`: modules emitted as bare `import '<module>';` statements.
    side_effect_imports: Vec<String>,
    /// `usedNamespaces`: modules some printed reference resolved through.
    used_namespaces: Vec<String>,
    generated_namespace_count: usize,
    /// `namespaceAliasConflicts`: names bound in the file that a generated alias must avoid
    /// (`AnalysisResult.namespaceAliasConflicts`).
    namespace_alias_conflicts: HashSet<String>,
    /// Inside `@angular/core` itself, generated imports of `@angular/core` go to `r3_symbols.ts`
    /// and internal symbols are remapped through `CORE_SUPPORTED_SYMBOLS`.
    r3_symbols_specifier: Option<String>,
}

impl Default for ImportManager {
    fn default() -> Self {
        Self::new()
    }
}

impl ImportManager {
    pub fn new() -> Self {
        Self::with_namespace_alias_conflicts(HashSet::new())
    }

    /// The `ExpressionPrinter` constructor with `namespaceAliasConflicts`.
    pub fn with_namespace_alias_conflicts(namespace_alias_conflicts: HashSet<String>) -> Self {
        let mut manager = Self {
            module_to_namespace: Vec::new(),
            side_effect_imports: Vec::new(),
            used_namespaces: Vec::new(),
            generated_namespace_count: 0,
            namespace_alias_conflicts,
            r3_symbols_specifier: None,
        };
        let core_namespace = manager.generate_namespace_alias();
        manager
            .module_to_namespace
            .push(("@angular/core".to_string(), core_namespace));
        manager
    }

    /// Configures `r3_symbols.ts` import redirection when compiling `@angular/core` itself.
    pub fn with_r3_symbols_specifier(mut self, r3_symbols_specifier: Option<String>) -> Self {
        self.r3_symbols_specifier = r3_symbols_specifier;
        self
    }

    /// Port of `ExpressionPrinter.rewriteSymbol` (`src/output_ast_printer.ts`): when compiling
    /// `@angular/core` itself, maps generated `@angular/core` symbol names to their exports from
    /// `r3_symbols.ts` (`CORE_SUPPORTED_SYMBOLS`).
    pub fn core_symbol<'a>(&self, symbol_name: &'a str) -> &'a str {
        if self.r3_symbols_specifier.is_none() {
            return symbol_name;
        }
        match symbol_name {
            "ɵsetClassMetadata" => "setClassMetadata",
            "ɵsetClassMetadataAsync" => "setClassMetadataAsync",
            "ɵNgModuleFactory" => "NgModuleFactory",
            other => other,
        }
    }

    fn rewrite_specifier<'a>(&'a self, module_name: &'a str) -> &'a str {
        if module_name == "@angular/core" {
            if let Some(spec) = self.r3_symbols_specifier.as_deref() {
                return spec;
            }
        }
        module_name
    }

    /// `generateNamespaceAlias`.
    fn generate_namespace_alias(&mut self) -> String {
        let alias = allocate_namespace_alias(
            self.generated_namespace_count,
            &self.namespace_alias_conflicts,
        );
        self.generated_namespace_count += 1;
        alias
    }

    /// `getOrCreateNamespace`: the alias `module_name` is reached through, minting the next
    /// `iN` on first use.
    pub fn get_or_create_namespace(&mut self, module_name: &str) -> String {
        if !self.used_namespaces.iter().any(|m| m == module_name) {
            self.used_namespaces.push(module_name.to_string());
        }
        if let Some((_, ns)) = self
            .module_to_namespace
            .iter()
            .find(|(m, _)| m == module_name)
        {
            return ns.clone();
        }
        let namespace = self.generate_namespace_alias();
        self.module_to_namespace
            .push((module_name.to_string(), namespace.clone()));
        namespace
    }

    /// The module a namespace alias `get_or_create_namespace` handed out stands for: the
    /// `ExternalExpr` a printed `<alias>.<name>` came from.
    pub fn module_for_namespace(&self, namespace_alias: &str) -> Option<&str> {
        self.module_to_namespace
            .iter()
            .find(|(_, ns)| ns == namespace_alias)
            .map(|(module, _)| module.as_str())
    }

    /// `addNamespaceImport`: registers a pre-bound namespace alias for printing (e.g. HMR
    /// `ɵhmr*` locals).
    pub fn add_namespace_import(&mut self, module_specifier: &str, namespace_alias: &str) {
        if let Some(entry) = self
            .module_to_namespace
            .iter_mut()
            .find(|(m, _)| m == module_specifier)
        {
            entry.1 = namespace_alias.to_string();
        } else {
            self.module_to_namespace
                .push((module_specifier.to_string(), namespace_alias.to_string()));
        }
    }

    /// `addSideEffectImport`.
    pub fn add_side_effect_import(&mut self, module_specifier: &str) {
        if !self
            .side_effect_imports
            .iter()
            .any(|m| m == module_specifier)
        {
            self.side_effect_imports.push(module_specifier.to_string());
        }
    }

    /// `getImportStatements`: the namespace imports printed references need, followed by the
    /// bare side-effect imports not already covered by a namespace import. `None` when there are
    /// none, which leaves files that do not use Angular unchanged.
    pub fn get_import_statements(&self) -> Option<String> {
        let mut statements = Vec::new();
        for (module_name, namespace) in &self.module_to_namespace {
            // Avoid changing files that do not use Angular.
            if !self.used_namespaces.contains(module_name) {
                continue;
            }
            statements.push(format!(
                "// @ts-ignore\nimport * as {} from '{}';",
                namespace,
                self.rewrite_specifier(module_name)
            ));
        }
        for module_name in &self.side_effect_imports {
            // A module already bound as a namespace import carries the same edge, so a bare
            // import on top of it would be redundant.
            if self.used_namespaces.contains(module_name) {
                continue;
            }
            statements.push(format!(
                "// @ts-ignore\nimport '{}';",
                self.rewrite_specifier(module_name)
            ));
        }
        (!statements.is_empty()).then(|| statements.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn conflicts(names: &[&str]) -> HashSet<String> {
        names.iter().map(|name| name.to_string()).collect()
    }

    /// `ExpressionPrinter`'s "should avoid conflicting names in namespaceAliasConflicts without
    /// cross-prefix overlap" (upstream ast_printer_spec, d3dedf53e4).
    #[test]
    fn avoids_namespace_alias_conflicts_without_cross_prefix_overlap() {
        let mut imports =
            ImportManager::with_namespace_alias_conflicts(conflicts(&["i0", "i0_1", "i1"]));
        assert_eq!(imports.get_or_create_namespace("@angular/core"), "i0_2");
        assert_eq!(imports.get_or_create_namespace("./a"), "i1_1");
        assert_eq!(imports.get_or_create_namespace("./b"), "i2");
        assert_eq!(
            imports.get_import_statements().as_deref(),
            Some(
                "// @ts-ignore\nimport * as i0_2 from '@angular/core';\n\
                 // @ts-ignore\nimport * as i1_1 from './a';\n\
                 // @ts-ignore\nimport * as i2 from './b';"
            )
        );
    }

    #[test]
    fn allocates_the_plain_alias_without_conflicts() {
        assert_eq!(allocate_namespace_alias(3, &HashSet::new()), "i3");
        assert_eq!(
            allocate_namespace_alias(0, &conflicts(&["i0", "i0_1", "i0_2"])),
            "i0_3"
        );
    }

    #[test]
    fn rewrites_angular_core_specifier_and_symbols_for_r3_symbols() {
        let mut imports =
            ImportManager::new().with_r3_symbols_specifier(Some("../r3_symbols".to_string()));
        assert_eq!(imports.get_or_create_namespace("@angular/core"), "i0");
        assert_eq!(imports.core_symbol("ɵsetClassMetadata"), "setClassMetadata");
        assert_eq!(
            imports.core_symbol("ɵsetClassMetadataAsync"),
            "setClassMetadataAsync"
        );
        assert_eq!(imports.core_symbol("ɵNgModuleFactory"), "NgModuleFactory");
        assert_eq!(
            imports.core_symbol("ɵɵdefineInjectable"),
            "ɵɵdefineInjectable"
        );
        assert_eq!(
            imports.get_import_statements().as_deref(),
            Some("// @ts-ignore\nimport * as i0 from '../r3_symbols';")
        );
    }
}
