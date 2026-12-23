# Playground (inline)

> The [Full-Page Visual Editor](playground/) adds visual editing, engine
> settings and resizable panels. This page embeds the same editor inline,
> with a read-only diagram, for quick checks.

Try JSONLogic expressions in your browser. This playground runs the `@goplasmatic/datalogic-ui` debugger on the datalogic-rs 5.10.0 engine, compiled to WebAssembly.

<div id="datalogic-playground" data-datalogic-playground></div>

## How to Use

1. **Logic**: Enter your JSONLogic expression in the Logic panel
2. **Data**: Enter the JSON data to evaluate against in the Data panel
3. **Result**: Read the evaluated output, or the engine's error with its type and failing operator
4. **Diagram**: View the diagram of your logic expression and step through the evaluation with the debugger controls (Space, arrow keys, Home/End once you click the diagram)
5. **Examples**: Use the **Load Example...** dropdown to load pre-built examples
6. **Templating**: Tick the checkbox to compile multi-key objects as output templates with embedded JSONLogic

## Quick Reference

### Basic Operators

| Operator | Example | Description |
|----------|---------|-------------|
| `var` | `{"var": "x"}` | Access variable |
| `==` | `{"==": [1, 1]}` | Equality |
| `>`, `<`, `>=`, `<=` | `{">": [5, 3]}` | Comparison |
| `and`, `or` | `{"and": [true, true]}` | Logical |
| `if` | `{"if": [cond, then, else]}` | Conditional |
| `+`, `-`, `*`, `/` | `{"+": [1, 2]}` | Arithmetic |

### Array Operations

| Operator | Example | Description |
|----------|---------|-------------|
| `map` | `{"map": [arr, expr]}` | Transform elements |
| `filter` | `{"filter": [arr, cond]}` | Filter elements |
| `reduce` | `{"reduce": [arr, expr, init]}` | Reduce to value |
| `all`, `some`, `none` | `{"all": [arr, cond]}` | Check conditions |

### String Operations

| Operator | Example | Description |
|----------|---------|-------------|
| `cat` | `{"cat": ["a", "b"]}` | Concatenate |
| `substr` | `{"substr": ["hello", 0, 2]}` | Substring |
| `in` | `{"in": ["@", "a@b.com"]}` | Contains |

## Example: Feature Flag

Determine if a user has access to a premium feature:

```json
{
  "and": [
    {"==": [{"var": "user.plan"}, "premium"]},
    {">=": [{"var": "user.accountAge"}, 30]}
  ]
}
```

Data:
```json
{
  "user": {
    "plan": "premium",
    "accountAge": 45
  }
}
```

## Example: Dynamic Pricing

Calculate a discounted price based on quantity:

```json
{
  "if": [
    {">=": [{"var": "quantity"}, 100]},
    {"*": [{"var": "price"}, 0.8]},
    {"if": [
      {">=": [{"var": "quantity"}, 50]},
      {"*": [{"var": "price"}, 0.9]},
      {"var": "price"}
    ]}
  ]
}
```

Data:
```json
{
  "quantity": 75,
  "price": 100
}
```

## Learn More

- [Operators Overview](operators/overview.md): Full operator documentation
- [Getting Started](getting-started/quick-start.md): Using the library in your stack
- [React Visual Debugger](react-ui/installation.md): Embed this visual editor and debugger into your own React app
- [Use Cases & Examples](use-cases/examples.md): Real-world recipes for feature flags, pricing, and validation
