# Task: MLP for the 4-Bit Parity Problem

## 1. Problem Statement

The goal is to build and train a Multi-Layered Perceptron (MLP) in C++ to solve the **4-bit parity problem**. The framework will be used to analyze the network's performance by creating an accuracy chart for various hidden layer sizes (`z`) and learning rates (`η`).

### Dataset Description

The dataset consists of all 16 possible 4-bit binary vectors.

-   **Input (`X`)**: A 4-dimensional vector `[x0, x1, x2, x3]` where each element is 0 or 1.
-   **Output (`y`)**: A single binary value determined by the **parity** of the input vector.

### Classification Rule

The target label `y` is 1 if the number of 1s in the input vector is odd, and 0 if it is even. This is equivalent to the XOR sum of the inputs.
> **y = (x0 + x1 + x2 + x3) mod 2**

This is a classic non-linearly separable problem that requires a hidden layer to be solved.

### Objective

The final output will be an accuracy chart that shows the model's performance for different hyperparameter combinations, trained for `10,000` epochs.

| z / η | 0.1 | 0.2 | 0.3 |
| :---: | :-: | :-: | :-: |
| **1** |  ?  |  ?  |  ?  |
| **2** |  ?  |  ?  |  ?  |
| **4** |  ?  |  ?  |  ?  |
| **8** |  ?  |  ?  |  ?  |
| **16**|  ?  |  ?  |  ?  |

## 2. Theoretical Foundation

The MLP architecture for this problem is `NN(4, z, 1)`, with an input layer of size 4, a hidden layer of size `z`, and an output layer of size 1.

### Loss Function: Binary Cross-Entropy

For binary classification problems, the **Binary Cross-Entropy (BCE)** loss function is more suitable than Mean Squared Error. It measures the dissimilarity between the predicted probability (`ŷ`) and the true binary label (`y`).

The BCE loss for a single sample is:
$$ L = -[y \ln(\hat{y}) + (1 - y) \ln(1 - \hat{y})] $$
This loss function penalizes confident and wrong predictions more heavily, leading to better convergence for classification tasks.

### Backpropagation with Binary Cross-Entropy

When using a **Sigmoid** activation function in the output layer, the BCE loss function has a remarkably simple derivative for the output layer's error term (`δ_2`).

#### 1. Output Layer Delta (`δ_2`)

The error term for the output neuron is simply the difference between the prediction and the true label:
$$ \delta_2 = \hat{y} - y $$
This simplification (which avoids the need to multiply by the sigmoid derivative) makes the backpropagation calculation more stable and efficient.

#### 2. Hidden Layer Delta (`δ_1`)

The error is then propagated back to the hidden layer. The delta for a hidden neuron is calculated by taking the weighted sum of the deltas from the next layer and multiplying it by the derivative of the hidden layer's activation function.
$$ \delta_1 = (\mathbf{W}_2^T \delta_2) \odot \sigma'(\mathbf{z}_1) $$
Where $\mathbf{z}_1$ are the pre-activation values of the hidden layer and $\sigma'(\mathbf{z}_1) = \mathbf{h}_1 \odot (1 - \mathbf{h}_1)$.

### Gradient Descent Update Rules

The weights and biases are updated using the calculated deltas:
-   **Layer 2 (Output) Updates**:
    $$ \mathbf{W}_2 \leftarrow \mathbf{W}_2 - \eta \cdot \delta_2 \cdot \mathbf{h}_1^T $$
    $$ b_2 \leftarrow b_2 - \eta \cdot \delta_2 $$
-   **Layer 1 (Hidden) Updates**:
    $$ \mathbf{W}_1 \leftarrow \mathbf{W}_1 - \eta \cdot \delta_1 \cdot \mathbf{x}^T $$
    $$ \mathbf{b}_1 \leftarrow \mathbf{b}_1 - \eta \cdot \delta_1 $$

## 3. C++ Implementation Strategy

-   **`class MultiLayeredPerceptron`**:
    -   The core logic will be updated to use the Binary Cross-Entropy loss derivative in the `backpropagate` method.
    -   The `train` method will log the BCE loss instead of MSE.
-   **`main()` function**:
    1.  **Data Generation**: Programmatically generate the 16x4 input matrix `X` and the corresponding 16x1 output vector `y` for the parity problem.
    2.  **Hyperparameter Loop**: Create nested loops to iterate through the specified hidden layer sizes `z` and learning rates `η`.
    3.  **Training and Evaluation**: For each combination of `(z, η)`:
        -   Instantiate a new `MultiLayeredPerceptron` model.
        -   Train it on the full dataset for `10,000` epochs.
        -   Test the trained model on the same dataset to calculate its accuracy (percentage of correct predictions).
    4.  **Output**: Print the final accuracy chart in a formatted way.
