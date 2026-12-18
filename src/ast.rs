#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DataType {
    Numerus,
    Textus,
    Veritas,
    Nihil,
    Collectio,
    Functio,
}

impl DataType {
    pub fn name(self) -> &'static str {
        match self {
            Self::Numerus => "numerus",
            Self::Textus => "textus",
            Self::Veritas => "veritas",
            Self::Nihil => "nihil",
            Self::Collectio => "collectio",
            Self::Functio => "functio",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Numerus(f64),
    Textus(String),
    Veritas(bool),
    Nihil,
    Collection(Vec<Value>),
    Function(String),
}

impl Value {
    pub fn data_type(&self) -> DataType {
        match self {
            Self::Numerus(_) => DataType::Numerus,
            Self::Textus(_) => DataType::Textus,
            Self::Veritas(_) => DataType::Veritas,
            Self::Nihil => DataType::Nihil,
            Self::Collection(_) => DataType::Collectio,
            Self::Function(_) => DataType::Functio,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ComparisonOperator {
    GreaterThan,
    GreaterThanOrEqual,
    LessThan,
    LessThanOrEqual,
    NotEqual,
    Equal,
    In,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LogicalOperator {
    And,
    Or,
    Xor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArithmeticOperator {
    Add,
    Subtract,
    Multiply,
    Divide,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expression {
    Literal(Value),
    Reference(String),
    Pars(LoopReference),
    Index(LoopReference),
    Collection(Vec<Expression>),
    Comparison {
        left: Box<Expression>,
        operator: ComparisonOperator,
        right: Box<Expression>,
    },
    Logical {
        left: Box<Expression>,
        operator: LogicalOperator,
        right: Box<Expression>,
    },
    Not(Box<Expression>),
    Arithmetic {
        left: Box<Expression>,
        operator: ArithmeticOperator,
        right: Box<Expression>,
    },
    Negate(Box<Expression>),
    Conditional {
        branches: Vec<ConditionalExpressionBranch>,
        otherwise: Option<Box<Expression>>,
    },
    FunctionReference(String),
    Invocation {
        callee: Box<Expression>,
        arguments: Vec<InvocationArgument>,
        line: usize,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct InvocationArgument {
    pub expression: Expression,
    pub invoke: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionParameter {
    pub name: String,
    pub expected_type: Option<DataType>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalExpressionBranch {
    pub condition: Expression,
    pub value: Expression,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConditionalBranch {
    pub condition: Expression,
    pub body: Vec<Statement>,
    pub line: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopReference {
    Current,
    Prior,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopTarget {
    Current,
    Prior,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrammaticalNumber {
    Singular,
    Plural,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RepeatSource {
    Count(usize),
    Range { start: Expression, end: Expression },
    Collection(Expression),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CollectExpression {
    pub source: RepeatSource,
    pub body: Vec<Statement>,
    pub value: Expression,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Initializer {
    Expression(Expression),
    Collect(CollectExpression),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Statement {
    Repeat {
        source: RepeatSource,
        body: Vec<Statement>,
        line: usize,
    },
    Add {
        value: Expression,
        collection: String,
        line: usize,
    },
    Remove {
        collection: String,
        index: Expression,
        line: usize,
    },
    Praeteri(LoopTarget),
    Exi(LoopTarget),
    Declaration {
        name: String,
        initializer: Initializer,
        expected_type: Option<DataType>,
        number: GrammaticalNumber,
        line: usize,
    },
    Assignment {
        name: String,
        initializer: Initializer,
        number: GrammaticalNumber,
        line: usize,
    },
    CollectionElementAssignment {
        collection: String,
        index: Expression,
        value: Expression,
        line: usize,
    },
    Conditional {
        branches: Vec<ConditionalBranch>,
        otherwise: Option<Vec<Statement>>,
    },
    FunctionDefinition {
        name: String,
        parameters: Option<Vec<FunctionParameter>>,
        expected_return_type: Option<DataType>,
        body: Vec<Statement>,
        line: usize,
    },
    Return {
        expression: Expression,
        line: usize,
    },
    Expression {
        expression: Expression,
        line: usize,
    },
}
