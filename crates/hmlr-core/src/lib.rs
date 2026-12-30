//! HMLR (HyperMedia Language Runtime) Core Library
//! Zero-dependency, pure Rust native runtime kernel.

pub mod parser_mx;
pub mod hir;
pub mod fx_engine;
pub mod codegen;
pub mod diagnostics;
pub mod installer;
pub mod spatial_inspector;

pub use parser_mx::{MXCell, MXDocument, MXLayer, MXMatrixDelta, MXParser, MXPin, MXTable};
pub use hir::{HIREnv, HIREvaluator, HIRNode, HIRVal};
pub use fx_engine::{eval_fx_expr, parse_fx_expr, parse_fx_policy, FxPolicyDocument};
pub use codegen::{CodegenEngine, DirectiveDef, DirectiveRegistry, ElementDef};
pub use diagnostics::{Diagnostic, DiagnosticEngine};
pub use installer::{BrowserInfo, HMLRProvisioner, SystemEnvironmentReport};
pub use spatial_inspector::{SpatialEntityTelemetry, SpatialInspector, SpatialSnapshot};
