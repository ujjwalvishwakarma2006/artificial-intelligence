# Task: Implementing a Single-Layer Perceptron in C++

## 1. Problem Statement

The objective is to build, train, and test a single-layer perceptron model from scratch in C++. The model will be trained on a custom, linearly separable dataset to perform binary classification. This task serves as a foundational exercise in understanding the core mechanics of neural networks.

### Dataset Description

The dataset consists of integers from 0 to 15. Each integer is transformed into a 4-dimensional binary vector, which serves as the input to the perceptron.

-   **Input**: A 4-dimensional vector `[x3, x2, x1, x0]` representing the binary form of an integer `i`. For example, the integer `13` is represented as `[1, 1, 0, 1]`.
-   **Output**: A single binary value `y`.

### Classification Rule

The target label `y` is determined by a linear decision boundary. The rule is defined as:
> **y = 1** if **1·x3 + 2·x2 + 4·x1 + 8·x0 > 12**, otherwise **y = 0**

This specific rule makes the dataset linearly separable, meaning a single-layer perceptron is sufficient to find a hyperplane that can correctly classify all data points.

## 2. Theoretical Foundation

The Perceptron is the simplest type of artificial neural network. It is a model of a single neuron that can be used for two-class (binary) classification problems.

### The Perceptron Model

A single neuron takes multiple binary inputs, `x1, x2, ..., xn`, and produces a single binary output. The neuron assigns a weight, `w1, w2, ..., wn`, to each input, which represents its relative importance. The neuron's output is determined by whether the weighted sum of the inputs crosses a certain threshold.

### Mathematical Model

The output of the perceptron is calculated as follows:

1.  **Compute the weighted sum** of the inputs (also known as the net input or activation):
    $$ z = (\sum_{i=0}^{n-1} w_i x_i) + b = \mathbf{w} \cdot \mathbf{x} + b $$
    Where:
    -   $\mathbf{x}$ is the input vector.
    -   $\mathbf{w}$ is the weight vector.
    -   $b$ is the bias term. The bias can be thought of as a way to shift the decision boundary.

2.  **Apply a step function** to produce the final output:
    $$ \hat{y} = \begin{cases} 1 & \text{if } z > 0 \\ 0 & \text{otherwise} \end{cases} $$
    This function acts as the activation function, producing a binary output.

### The Perceptron Learning Algorithm

The network "learns" by iteratively adjusting its weights and bias to minimize classification errors on the training data.

1.  **Initialization**: Initialize the weights `w` and bias `b` to zero or small random numbers.
2.  **Iteration**: For each training example `(x, y)`:
    a.  **Make a prediction**: Calculate the predicted output `ŷ` using the current weights and bias.
    b.  **Calculate the error**: `error = y - ŷ`. The error will be `0`, `+1`, or `-1`.
    c.  **Update the weights**: If the error is non-zero, update each weight `wi` according to the rule:
        $$ w_i(\text{new}) = w_i(\text{old}) + \eta \cdot \text{error} \cdot x_i $$
    d.  **Update the bias**:
        $$ b(\text{new}) = b(\text{old}) + \eta \cdot \text{error} $$
    Where $\eta$ is the **learning rate**, a small positive constant (e.g., 0.1) that controls the size of the weight adjustments.

3.  **Repeat**: The process is repeated for a fixed number of epochs (passes through the entire dataset) or until the error for all training examples becomes zero.

## 3. C++ Implementation Strategy

The provided `Solution1.cpp` implements this logic using a class-based approach.

-   **`class Perceptron`**: Encapsulates the entire model.
    -   `std::vector<double> w`: Stores the 4 weights for the input features.
    -   `double b`: Stores the bias term.
    -   `double LEARNING_RATE`: A constant defining the learning rate $\eta$.
    -   **`oneTrainingStep(X, y)`**: Performs one pass through the dataset and updates weights for any misclassified points.
    -   **`fit(X, y, epochs)`**: The main training loop that calls `oneTrainingStep` repeatedly.
    -   **`predict(X)`**: Uses the trained weights and bias to make predictions on new data.

-   **`main()` function**:
    1.  **Data Preparation**: Creates the dataset `X` (16x4 binary vectors) and `y` (target labels) based on the classification rule.
    2.  **Model Instantiation**: Creates an instance of the `Perceptron` class.
    3.  **Training**: Calls the `fit` method to train the model on the dataset.
    4.  **Evaluation**: Calls the `predict` method and compares the predictions against the actual labels to verify the model's accuracy.
Given a lineary separable dataset, build and train a single layer Perceptron Model.

The dataset is described as follows:

> y = 1 if 8x_0 + 4x_1 + 2x_2 + x_3 > 12

x_i's can only be zero or 1
