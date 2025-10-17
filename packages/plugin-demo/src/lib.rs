use swc_core::ecma::{
    ast::Program,
};
use swc_core::plugin::{plugin_transform, proxies::TransformPluginProgramMetadata};
use swc_common::{plugin::metadata::TransformPluginMetadataContextKind};

#[plugin_transform]
pub fn process_transform(program: Program, _metadata: TransformPluginProgramMetadata) -> Program {
    println!("env in metatdata context: {:?}", &_metadata
        .get_context(&TransformPluginMetadataContextKind::Env).unwrap_or_default());
    program
}