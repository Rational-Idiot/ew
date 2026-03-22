use inkwell::{
    builder::Builder,
    context::Context,
    module::Module,
    values::{FunctionValue, PointerValue},
};
use std::collections::HashMap;

pub struct Codegen<'a> {
    context: &'a Context,
    module: Module<'a>,
    builder: Builder<'a>,

    variables: HashMap<String, PointerValue<'a>>,
    funcitons: HashMap<String, FunctionValue<'a>>,
    cur_fn: Option<FunctionValue<'a>>,
}

impl<'a> Codegen<'a> {
    pub fn new(ctx: &'a Context, module_name: &str) -> Self {
        let module = ctx.create_module(module_name);
        let builder = ctx.create_builder();

        Codegen {
            context: ctx,
            module,
            builder,
            variables: HashMap::new(),
            funcitons: HashMap::new(),
            cur_fn: None,
        }
    }
}
