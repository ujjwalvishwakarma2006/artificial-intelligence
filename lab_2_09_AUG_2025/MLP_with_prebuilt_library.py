"""
This script trains and evaluates a Multi-Layered Perceptron (MLP)
using the scikit-learn library to solve the 4-bit parity problem.

It systematically tests different combinations of hidden layer sizes and
learning rates, then prints a final accuracy chart to summarize the results.
"""

import numpy as np
from sklearn.neural_network import MLPClassifier
from sklearn.metrics import accuracy_score
from sklearn.exceptions import ConvergenceWarning
import warnings

def main():
    """
    Main function to run the MLP experiment.
    """
    # --- 1. Initialize Dataset ---
    # Generate all 16 possible 4-bit binary vectors
    X = np.array([[i, j, k, l] for i in range(2) for j in range(2) for k in range(2) for l in range(2)])
    # Generate the corresponding parity labels (y=1 if sum of bits is odd, else 0)
    y = np.array([(X[i][0] + X[i][1] + X[i][2] + X[i][3]) % 2 for i in range(16)])

    # --- 2. Define Hyperparameter Ranges ---
    z_val = [1, 2, 4, 8, 16]  # Hidden layer sizes
    nu_val = [0.1, 0.2, 0.3]   # Learning rates

    # Initialize a 2D list to store accuracy results
    results = [[0 for _ in range(len(nu_val))] for _ in range(len(z_val))]

    print("Running experiments with scikit-learn MLPClassifier...")
    # Suppress ConvergenceWarning, which is expected when max_iter is reached
    # without the loss converging perfectly.
    warnings.filterwarnings("ignore", category=ConvergenceWarning)

    # --- 3. Run Experiments ---
    for z in z_val:
        for nu in nu_val:
            # Instantiate the MLP model with specific parameters
            mlp = MLPClassifier(
                hidden_layer_sizes=(z,),  # Number of neurons in the hidden layer
                activation='logistic',    # Sigmoid activation function
                solver='sgd',             # Stochastic Gradient Descent optimizer
                learning_rate_init=nu,    # The learning rate (eta)
                batch_size=1,             # Online learning (one sample at a time)
                max_iter=10000,           # Maximum number of epochs
                momentum=0.0,             # No momentum for this experiment
                alpha=0.0,                # No L2 regularization
                random_state=7,           # Seed for reproducibility
                n_iter_no_change=10000    # Disable early stopping
            )
            
            # Train the model on the dataset
            mlp.fit(X, y)
            
            # Make predictions on the training data
            pred = mlp.predict(X)
            
            # Calculate and store the accuracy
            acc = accuracy_score(y, pred)
            results[z_val.index(z)][nu_val.index(nu)] = acc
            
            print(f"  z: {z:<2}, eta: {nu:.1f} -> Accuracy: {acc:.2%}, Final Loss: {mlp.loss_:.4f}")
        print()

    # --- 4. Print the Final Accuracy Chart ---
    print("\n--- Accuracy Chart (z vs eta) using scikit-learn ---")
    print("z/η   |  0.1   |  0.2   |  0.3   |")
    print("------|--------|--------|--------|")
    for i in range(len(z_val)):
        print(f"{z_val[i]:<4}  |", end="")
        for j in range(len(nu_val)):
            print(f" {results[i][j]:<6.2%} |", end="")
        print()

if __name__ == "__main__":
    main()
