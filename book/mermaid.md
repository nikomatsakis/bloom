# Flowcharts and sequence diagrams

The Mermaid flora supplies two diagram varietals. A **flowchart** declaration describes steps and the paths between them. A **sequence diagram** declaration describes participants and the messages they exchange in order.

> **`A-mermaid-varietals`**: **Flowcharts and sequence diagrams are distinct Bloom varietals**
> Property: The Mermaid flora declares a flowchart varietal and a sequence diagram varietal. Each has its own grammar in the [Bloom JSON dialect](flora.md#A-flora-grammar-dialect).
> Authority: `R-flora-vocabulary`
> - Criterion `diagram-varietals` [test]: Load the Mermaid flora and parse one flowchart declaration and one sequence diagram declaration. Check that Bloom associates each declaration with its corresponding Mermaid varietal.

For example, a flowchart could describe the paths a character takes when equipping an item, including what happens when the slot is occupied. A sequence diagram could describe how the inventory and equipment components exchange messages during that operation.
