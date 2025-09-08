// This code can be run on any C++ compiler even on web-based compilers 
// like onlinegdb.com or repl.it
// You are not required to run this code on your local machine.

#include <iostream>
#include <vector>
#include <cmath>
#include <random>
#include <cassert>
#include <numeric>
#include <iomanip>

// --- Activation Functions ---

/**
 * @brief The sigmoid activation function. Maps any value to the range (0, 1).
 * @param x The input value.
 * @return The sigmoid of x.
 */
double sigmoid(double x) {
    return 1.0 / (1.0 + std::exp(-x));
}

/**
 * @brief The derivative of the sigmoid function.
 * @param x The output of the sigmoid function (sigmoid(x)).
 * @return The derivative value.
 */
double sigmoid_derivative(double x) {
    return x * (1.0 - x);
}

/**
 * @brief Calculates the Binary Cross-Entropy loss.
 * @param predicted The predicted output probability.
 * @param actual The true binary label (0 or 1).
 * @return The BCE loss value.
 */
double binary_cross_entropy(double predicted, double actual) {
    // Add a small epsilon to prevent log(0)
    const double epsilon = 1e-12;
    predicted = std::max(epsilon, std::min(1.0 - epsilon, predicted));
    return - (actual * std::log(predicted) + (1.0 - actual) * std::log(1.0 - predicted));
}


// --- Neuron Class ---

/**
 * @class Neuron
 * @brief Represents a single neuron in a neural network layer.
 */
class Neuron {
public:
    std::vector<double> weights;
    double bias;
    double output;
    double delta;

    /**
     * @brief Constructs a Neuron.
     * @param input_size The number of inputs to this neuron, which determines the number of weights.
     */
    Neuron(int input_size) {
        bias = 0.0;
        std::random_device rd;
        std::mt19937 gen(rd());
        std::uniform_real_distribution<> dis(-1.0, 1.0);
        for (int i = 0; i < input_size; ++i) {
            weights.push_back(dis(gen));
        }
    }

    /**
     * @brief Calculates the neuron's output for a given set of inputs.
     * @param inputs A vector of input values from the previous layer.
     * @return The neuron's output after applying the activation function.
     */
    double activate(const std::vector<double>& inputs) {
        assert(inputs.size() == weights.size() && "Mismatch between number of inputs and weights.");
        double activation = bias;
        for (size_t i = 0; i < weights.size(); ++i) {
            activation += weights[i] * inputs[i];
        }
        output = sigmoid(activation);
        return output;
    }
};


// --- Layer Class ---

/**
 * @class Layer
 * @brief Represents a layer of neurons.
 */
class Layer {
public:
    std::vector<Neuron> neurons;

    Layer(int num_neurons, int input_size) {
        for (int i = 0; i < num_neurons; ++i) {
            neurons.emplace_back(input_size);
        }
    }
};


// --- MultiLayeredPerceptron Class ---

/**
 * @class MultiLayeredPerceptron
 * @brief Represents the complete MLP network for the 4-bit parity problem.
 */
class MultiLayeredPerceptron {
private:
    std::vector<Layer> layers;
    double learning_rate;

public:
    /**
     * @brief Constructs the MLP.
     * @param layer_sizes A vector defining the number of neurons in each layer.
     * @param lr The learning rate for training.
     */
    MultiLayeredPerceptron(const std::vector<int>& layer_sizes, double lr) : learning_rate(lr) {
        if (layer_sizes.size() < 2) {
            throw std::invalid_argument("Network must have at least an input and an output layer.");
        }
        for (size_t i = 1; i < layer_sizes.size(); ++i) {
            layers.emplace_back(layer_sizes[i], layer_sizes[i-1]);
        }
    }

    /**
     * @brief Performs the feedforward pass.
     * @param inputs The input vector for the network.
     * @return The output vector from the final layer.
     */
    std::vector<double> feedforward(std::vector<double> inputs) {
        for (Layer& layer : layers) {
            std::vector<double> new_inputs;
            for (Neuron& neuron : layer.neurons) {
                new_inputs.push_back(neuron.activate(inputs));
            }
            inputs = new_inputs;
        }
        return inputs;
    }

    /**
     * @brief Performs backpropagation using the simplified derivative of BCE loss.
     * @param expected The vector of expected output values.
     */
    void backpropagate(const std::vector<double>& expected) {
        for (int i = layers.size() - 1; i >= 0; --i) {
            Layer& layer = layers[i];
            
            if (i == layers.size() - 1) {
                // --- Output Layer ---
                // With BCE loss and sigmoid activation, the output delta is simply (prediction - actual).
                for (size_t j = 0; j < layer.neurons.size(); ++j) {
                    Neuron& neuron = layer.neurons[j];
                    neuron.delta = neuron.output - expected[j];
                }
            } else {
                // --- Hidden Layer ---
                for (size_t j = 0; j < layer.neurons.size(); ++j) {
                    double error = 0.0;
                    const Layer& next_layer = layers[i + 1];
                    for (const Neuron& next_neuron : next_layer.neurons) {
                        error += next_neuron.weights[j] * next_neuron.delta;
                    }
                    layer.neurons[j].delta = error * sigmoid_derivative(layer.neurons[j].output);
                }
            }
        }
    }

    /**
     * @brief Updates the weights and biases of the entire network.
     * @param inputs The original input vector for the training sample.
     */
    void update_weights(const std::vector<double>& inputs) {
        for (size_t i = 0; i < layers.size(); ++i) {
            const std::vector<double>& current_inputs = (i == 0) ? inputs : get_layer_outputs(i - 1);
            for (Neuron& neuron : layers[i].neurons) {
                for (size_t j = 0; j < current_inputs.size(); ++j) {
                    neuron.weights[j] -= learning_rate * neuron.delta * current_inputs[j];
                }
                neuron.bias -= learning_rate * neuron.delta;
            }
        }
    }

    /**
     * @brief Trains the network on a dataset for a specified number of epochs.
     * @param training_data A vector of pairs, where each pair is an input vector and its expected output vector.
     * @param epochs The number of times to iterate through the entire dataset.
     */
    void train(const std::vector<std::pair<std::vector<double>, std::vector<double>>>& training_data, int epochs) {
        // Determine the logging frequency. Log 10 times during training.
        const int log_frequency = (epochs > 10) ? epochs / 10 : 1;

        for (int epoch = 0; epoch < epochs; ++epoch) {
            double total_loss = 0;
            for (const auto& sample : training_data) {
                const std::vector<double>& inputs = sample.first;
                const std::vector<double>& expected = sample.second;

                std::vector<double> outputs = feedforward(inputs);
                total_loss += binary_cross_entropy(outputs[0], expected[0]);

                backpropagate(expected);
                update_weights(inputs);
            }

            // Log loss and accuracy periodically
            if ((epoch + 1) % log_frequency == 0 || epoch == epochs - 1) {
                int correct_predictions = 0;
                for (const auto& sample : training_data) {
                    std::vector<double> prediction = feedforward(sample.first);
                    int predicted_label = (prediction[0] > 0.5) ? 1 : 0;
                    if (predicted_label == static_cast<int>(sample.second[0])) {
                        correct_predictions++;
                    }
                }
                double accuracy = static_cast<double>(correct_predictions) / training_data.size() * 100.0;
                
                // Use carriage return to create a "live" update on a single line
                std::cout << "\r  Epoch " << std::setw(5) << epoch + 1 << "/" << epochs
                          << " -> Avg Loss: " << std::fixed << std::setprecision(4) << (total_loss / training_data.size())
                          << ", Accuracy: " << std::fixed << std::setprecision(2) << accuracy << "%" << std::flush;
            }
        }
        // Print a newline at the end to move to the next line in the console
        std::cout << std::endl;
    }

private:
    /**
     * @brief Helper function to get the outputs of all neurons in a specific layer.
     */
    std::vector<double> get_layer_outputs(int layer_index) const {
        std::vector<double> outputs;
        for (const auto& neuron : layers[layer_index].neurons) {
            outputs.push_back(neuron.output);
        }
        return outputs;
    }
};


// --- Main Function (Driver Code) ---

/**
 * @brief Generates the 4-bit parity dataset.
 * @return A vector of pairs, where each pair is a 4D input vector and its 1D parity label.
 */
std::vector<std::pair<std::vector<double>, std::vector<double>>> generate_parity_data() {
    std::vector<std::pair<std::vector<double>, std::vector<double>>> data;
    for (int i = 0; i < 16; ++i) {
        std::vector<double> input(4);
        int sum = 0;
        for (int j = 0; j < 4; ++j) {
            input[j] = (i >> j) & 1;
            sum += static_cast<int>(input[j]);
        }
        std::vector<double> output = {static_cast<double>(sum % 2)};
        data.push_back({input, output});
    }
    return data;
}

int main() {
    // --- 1. Generate the 4-bit Parity Dataset ---
    auto dataset = generate_parity_data();

    // --- 2. Define Hyperparameter Ranges ---
    std::vector<int> hidden_layer_sizes = {1, 2, 4, 8, 16};
    std::vector<double> learning_rates = {0.1, 0.2, 0.3};
    const int epochs = 10000;

    std::vector<std::vector<double>> accuracy_chart(hidden_layer_sizes.size(), std::vector<double>(learning_rates.size()));

    // --- 3. Run Experiments ---
    for (size_t i = 0; i < hidden_layer_sizes.size(); ++i) {
        for (size_t j = 0; j < learning_rates.size(); ++j) {
            int z = hidden_layer_sizes[i];
            double eta = learning_rates[j];

            std::cout << "Training with z=" << z << ", eta=" << eta << "..." << std::endl;

            // Define network architecture: 4 input, z hidden, 1 output
            std::vector<int> architecture = {4, z, 1};
            MultiLayeredPerceptron mlp(architecture, eta);

            // Train the network
            mlp.train(dataset, epochs);

            // Test the network and calculate accuracy
            int correct_predictions = 0;
            for (const auto& sample : dataset) {
                std::vector<double> prediction = mlp.feedforward(sample.first);
                // Round prediction to 0 or 1 for comparison
                int predicted_label = (prediction[0] > 0.5) ? 1 : 0;
                if (predicted_label == static_cast<int>(sample.second[0])) {
                    correct_predictions++;
                }
            }
            double accuracy = static_cast<double>(correct_predictions) / dataset.size() * 100.0;
            accuracy_chart[i][j] = accuracy;
        }
    }

    // --- 4. Print the Accuracy Chart ---
    std::cout << "\n--- Accuracy Chart (z vs eta) ---\n" << std::endl;
    std::cout << std::fixed << std::setprecision(1);
    std::cout << "z/eta |";
    for (double eta : learning_rates) {
        std::cout << "  " << eta << "  |";
    }
    std::cout << "\n------|";
    for (size_t j = 0; j < learning_rates.size(); ++j) std::cout << "-------|";
    std::cout << std::endl;

    for (size_t i = 0; i < hidden_layer_sizes.size(); ++i) {
        std::cout << std::setw(4) << hidden_layer_sizes[i] << "  |";
        for (size_t j = 0; j < learning_rates.size(); ++j) {
            std::cout << std::setw(6) << accuracy_chart[i][j] << "%|";
        }
        std::cout << std::endl;
    }

    return 0;
}
