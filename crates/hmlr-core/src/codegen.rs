//! HMLR Single-Source Schema Registry & Codegen Engine
//! Owns canonical hyperstackhtmx & goscript directive/element ASTs,
//! supports project-specific hy-* / hx-* schema overrides, and emits
//! schema/hyperstack.mx, Go structs/constants, and TypeScript bindings.

use crate::parser_mx::MXParser;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
pub struct DirectiveDef {
    pub name: String,
    pub prefix: String,
    pub kind: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ElementDef {
    pub tag: String,
    pub attributes: Vec<String>,
    pub description: String,
}

#[derive(Debug, Clone)]
pub struct DirectiveRegistry {
    pub version: String,
    pub directives: BTreeMap<String, DirectiveDef>,
    pub elements: BTreeMap<String, ElementDef>,
    pub custom_prefixes: Vec<String>,
}

impl DirectiveRegistry {
    pub fn default_hyperstack() -> Self {
        let mut reg = Self {
            version: "1.7.0".to_string(),
            directives: BTreeMap::new(),
            elements: BTreeMap::new(),
            custom_prefixes: vec!["hx-".to_string(), "hy-".to_string()],
        };

        let core_directives = [
            ("hx-text", "hx-", "binding", "Reactive textContent binding"),
            ("hx-show", "hx-", "binding", "Reactive display toggle binding"),
            ("hx-style", "hx-", "binding", "Reactive inline style map binding"),
            ("hx-class", "hx-", "binding", "Reactive CSS class toggle binding"),
            ("hx-bind", "hx-", "binding", "Two-way input/signal binding"),
            ("hx-for", "hx-", "control", "Scoped loop template iteration"),
            ("hx-state", "hx-", "state", "Declarative initial state script marker"),
            ("hx-get", "hx-", "transport", "Hypermedia GET request trigger"),
            ("hx-post", "hx-", "transport", "Hypermedia POST request trigger"),
            ("hx-target", "hx-", "transport", "Swap target selector"),
            ("hx-swap", "hx-", "transport", "DOM morph/swap strategy"),
            ("hx-action", "hx-", "event", "CSP-safe declarative action handler"),
            ("@click", "@", "event", "Scoped click handler"),
        ];

        for (name, prefix, kind, desc) in core_directives {
            reg.directives.insert(
                name.to_string(),
                DirectiveDef {
                    name: name.to_string(),
                    prefix: prefix.to_string(),
                    kind: kind.to_string(),
                    description: desc.to_string(),
                },
            );
        }

        let core_elements = [
            ("hx-viewport", vec!["3denv", "3datmos", "3dcamera"], "htmFX 3D spatial viewport host"),
            ("hx-mesh", vec!["src", "pos", "rot", "scale"], "htmFX 3D mesh node"),
            ("hx-particle", vec!["preset", "count", "emitter"], "htmFX GPU particle emitter"),
        ];

        for (tag, attrs, desc) in core_elements {
            reg.elements.insert(
                tag.to_string(),
                ElementDef {
                    tag: tag.to_string(),
                    attributes: attrs.into_iter().map(String::from).collect(),
                    description: desc.to_string(),
                },
            );
        }

        reg
    }

    /// Registers a project-specific `hy-*` / `hx-*` goscript directive override without modifying the core lexer.
    pub fn register_override(&mut self, name: &str, prefix: &str, kind: &str, description: &str) {
        if !self.custom_prefixes.iter().any(|p| p == prefix) {
            self.custom_prefixes.push(prefix.to_string());
        }
        self.directives.insert(
            name.to_string(),
            DirectiveDef {
                name: name.to_string(),
                prefix: prefix.to_string(),
                kind: kind.to_string(),
                description: description.to_string(),
            },
        );
    }

    /// Loads schema definitions and `@model DirectiveOverride` extensions from a `.mx` document.
    pub fn apply_schema_extension(&mut self, mx_source: &str) {
        let doc = MXParser::parse(mx_source);
        if let Some(ver) = doc.meta.get("version") {
            self.version = ver.trim_matches('"').to_string();
        }

        for table in &doc.tables {
            if table.model == "DirectiveSpec" || table.model == "DirectiveOverride" {
                for row in &table.rows {
                    let name = row.get("name").map(|s| s.as_ref()).unwrap_or("").trim();
                    if name.is_empty() {
                        continue;
                    }
                    let prefix = row
                        .get("prefix")
                        .map(|s| s.as_ref())
                        .unwrap_or_else(|| if name.starts_with("hy-") { "hy-" } else { "hx-" });
                    let kind = row.get("kind").map(|s| s.as_ref()).unwrap_or("extension");
                    let desc = row
                        .get("description")
                        .map(|s| s.as_ref())
                        .unwrap_or("Custom schema directive");
                    self.register_override(name, prefix, kind, desc);
                }
            } else if table.model == "ElementSpec" {
                for row in &table.rows {
                    let tag = row.get("tag").map(|s| s.as_ref()).unwrap_or("").trim();
                    if tag.is_empty() {
                        continue;
                    }
                    let attrs: Vec<String> = row
                        .get("attributes")
                        .map(|s| s.split(',').map(|a| a.trim().to_string()).filter(|a| !a.is_empty()).collect())
                        .unwrap_or_default();
                    let desc = row
                        .get("description")
                        .map(|s| s.as_ref())
                        .unwrap_or("Custom hypermedia element");
                    self.elements.insert(
                        tag.to_string(),
                        ElementDef {
                            tag: tag.to_string(),
                            attributes: attrs,
                            description: desc.to_string(),
                        },
                    );
                }
            }
        }
    }

    pub fn is_registered(&self, attr_name: &str) -> bool {
        self.directives.contains_key(attr_name)
    }
}

pub struct CodegenEngine;

impl CodegenEngine {
    /// Emits canonical `schema/hyperstack.mx` from the single-source AST registry.
    pub fn emit_hyperstack_mx(reg: &DirectiveRegistry) -> String {
        let mut out = String::new();
        out.push_str("@meta\n");
        out.push_str("  generator: \"hmlr-codegen\"\n");
        out.push_str(&format!("  version: \"{}\"\n", reg.version));
        out.push_str("  source_of_truth: \"hyperlibs/HMLR\"\n\n");

        out.push_str("@model DirectiveSpec\n");
        out.push_str("  name: string\n");
        out.push_str("  prefix: string\n");
        out.push_str("  kind: string\n");
        out.push_str("  description: string\n\n");

        out.push_str("@model ElementSpec\n");
        out.push_str("  tag: string\n");
        out.push_str("  attributes: string\n");
        out.push_str("  description: string\n\n");

        out.push_str("## Directives | @model DirectiveSpec\n");
        out.push_str("| name | prefix | kind | description |\n");
        out.push_str("| --- | --- | --- | --- |\n");
        for d in reg.directives.values() {
            out.push_str(&format!(
                "| {} | {} | {} | {} |\n",
                d.name,
                d.prefix,
                d.kind,
                d.description.replace('|', "\\|")
            ));
        }

        out.push_str("\n## Elements | @model ElementSpec\n");
        out.push_str("| tag | attributes | description |\n");
        out.push_str("| --- | --- | --- |\n");
        for e in reg.elements.values() {
            out.push_str(&format!(
                "| {} | {} | {} |\n",
                e.tag,
                e.attributes.join(", "),
                e.description.replace('|', "\\|")
            ));
        }
        out
    }

    /// Emits Go component structs and directive constants for `goscript` from the same AST.
    pub fn emit_go_bindings(reg: &DirectiveRegistry, package_name: &str) -> String {
        let mut out = String::new();
        out.push_str(&format!("// Code generated by HMLR v{}; DO NOT EDIT.\n", reg.version));
        out.push_str(&format!("package {}\n\n", package_name));
        out.push_str("const (\n");
        for d in reg.directives.values() {
            let ident = Self::to_pascal_ident(&d.name, "Attr");
            out.push_str(&format!("\t{} = \"{}\"\n", ident, d.name));
        }
        for e in reg.elements.values() {
            let ident = Self::to_pascal_ident(&e.tag, "Tag");
            out.push_str(&format!("\t{} = \"{}\"\n", ident, e.tag));
        }
        out.push_str(")\n\n");

        out.push_str("type DirectiveSpec struct {\n");
        out.push_str("\tName        string\n");
        out.push_str("\tPrefix      string\n");
        out.push_str("\tKind        string\n");
        out.push_str("\tDescription string\n");
        out.push_str("}\n\n");

        out.push_str("var RegisteredDirectives = []DirectiveSpec{\n");
        for d in reg.directives.values() {
            out.push_str(&format!(
                "\t{{Name: \"{}\", Prefix: \"{}\", Kind: \"{}\", Description: \"{}\"}},\n",
                d.name,
                d.prefix,
                d.kind,
                d.description.replace('"', "\\\"")
            ));
        }
        out.push_str("}\n");
        out
    }

    /// Emits lightweight TypeScript constants for `hyperstackhtmx` from the same AST.
    pub fn emit_ts_bindings(reg: &DirectiveRegistry) -> String {
        let mut out = String::new();
        out.push_str(&format!("// Code generated by HMLR v{}; DO NOT EDIT.\n", reg.version));
        out.push_str("export const HMLR_DIRECTIVES = {\n");
        for d in reg.directives.values() {
            let ident = Self::to_upper_snake(&d.name);
            out.push_str(&format!("  {}: \"{}\",\n", ident, d.name));
        }
        out.push_str("} as const;\n\n");
        out.push_str("export const HMLR_ELEMENTS = {\n");
        for e in reg.elements.values() {
            let ident = Self::to_upper_snake(&e.tag);
            out.push_str(&format!("  {}: \"{}\",\n", ident, e.tag));
        }
        out.push_str("} as const;\n");
        out
    }

    fn to_pascal_ident(raw: &str, prefix: &str) -> String {
        let mut out = String::from(prefix);
        for part in raw.split(|c: char| !c.is_alphanumeric()).filter(|s| !s.is_empty()) {
            let mut chars = part.chars();
            if let Some(first) = chars.next() {
                out.push(first.to_ascii_uppercase());
                out.extend(chars);
            }
        }
        out
    }

    fn to_upper_snake(raw: &str) -> String {
        raw.trim_start_matches('@')
            .chars()
            .map(|c| if c.is_alphanumeric() { c.to_ascii_uppercase() } else { '_' })
            .collect()
    }
}
