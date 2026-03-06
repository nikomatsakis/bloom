/// A parsed Bloom program.
#[derive(Debug)]
pub struct BloomProgram {
    pub structs: Vec<BloomStruct>,
    pub enums: Vec<BloomEnum>,
    pub functions: Vec<BloomFn>,
    pub impl_blocks: Vec<BloomImpl>,
}

#[derive(Debug)]
pub struct BloomStruct {
    pub name: String,
    pub fields: Vec<BloomField>,
}

#[derive(Debug)]
pub struct BloomField {
    pub name: String,
    pub ty: String,
}

#[derive(Debug)]
pub struct BloomEnum {
    pub name: String,
    pub variants: Vec<BloomVariant>,
}

#[derive(Debug)]
pub struct BloomVariant {
    pub name: String,
    pub fields: Vec<BloomField>,
}

#[derive(Debug)]
pub struct BloomImpl {
    pub type_name: String,
    pub methods: Vec<BloomFn>,
}

#[derive(Debug)]
pub struct BloomFn {
    pub name: String,
    pub params: Vec<BloomParam>,
    pub return_type: Option<String>,
    pub body: String,
}

#[derive(Debug)]
pub struct BloomParam {
    pub name: String,
    pub ty: String,
}
