#include <iostream>
#include <vector>
#include <cmath>
#include <numeric>
#include <iomanip>
#include <cstdlib>
#include <ctime>
using namespace std;

double sigmoid(double x) {
    return 1.0 / (1.0 + exp(-x));
}

double sigmoid_derivative(double x) {
    return x * (1.0 - x);
}

double binary_cross_entropy(double predicted, double actual) {
    const double epsilon = 1e-12;
    predicted = max(epsilon, min(1.0 - epsilon, predicted));
    return - (actual * log(predicted) + (1.0 - actual) * log(1.0 - predicted));
}

class Neuron {
public:
    vector<double> weights;
    double bias;
    double output;
    double delta;

    Neuron(int input_size) {
        bias = ((double)rand() / RAND_MAX) * 2.0 - 1.0;
        for (int i = 0; i < input_size; ++i) {
            weights.push_back(((double)rand() / RAND_MAX) * 2.0 - 1.0);
        }
    }

    double activate(const vector<double>& inputs) {
        double activation = bias;
        for (size_t i = 0; i < weights.size(); ++i) {
            activation += weights[i] * inputs[i];
        }
        output = sigmoid(activation);
        return output;
    }
};

class Layer {
public:
    vector<Neuron> neurons;

    Layer(int num_neurons, int input_size) {
        for (int i = 0; i < num_neurons; ++i) {
            neurons.emplace_back(input_size);
        }
    }
};

class MultiLayeredPerceptron {
private:
    vector<Layer> layers;
    double learning_rate;

public:
    MultiLayeredPerceptron(const vector<int>& layer_sizes, double lr) : learning_rate(lr) {
        for (size_t i = 1; i < layer_sizes.size(); ++i) {
            layers.emplace_back(layer_sizes[i], layer_sizes[i-1]);
        }
    }

    vector<double> feedforward(vector<double> inputs) {
        for (Layer& layer : layers) {
            vector<double> new_inputs;
            for (Neuron& neuron : layer.neurons) {
                new_inputs.push_back(neuron.activate(inputs));
            }
            inputs = new_inputs;
        }
        return inputs;
    }

    void backpropagate(const vector<double>& expected) {
        for (int i = layers.size() - 1; i >= 0; --i) {
            Layer& layer = layers[i];
            
            if (i == layers.size() - 1) {
                for (size_t j = 0; j < layer.neurons.size(); ++j) {
                    Neuron& neuron = layer.neurons[j];
                    neuron.delta = neuron.output - expected[j];
                }
            } else {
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

    void update_weights(const vector<double>& inputs) {
        for (size_t i = 0; i < layers.size(); ++i) {
            const vector<double>& current_inputs = (i == 0) ? inputs : get_layer_outputs(i - 1);
            for (Neuron& neuron : layers[i].neurons) {
                for (size_t j = 0; j < current_inputs.size(); ++j) {
                    neuron.weights[j] -= learning_rate * neuron.delta * current_inputs[j];
                }
                neuron.bias -= learning_rate * neuron.delta;
            }
        }
    }

    void train(const vector<pair<vector<double>, vector<double>>>& training_data, int epochs) {
        const int log_frequency = (epochs > 10) ? epochs / 10 : 1;

        for (int epoch = 0; epoch < epochs; ++epoch) {
            double total_loss = 0;
            for (const auto& sample : training_data) {
                const vector<double>& inputs = sample.first;
                const vector<double>& expected = sample.second;

                vector<double> outputs = feedforward(inputs);
                total_loss += binary_cross_entropy(outputs[0], expected[0]);

                backpropagate(expected);
                update_weights(inputs);
            }

            if ((epoch + 1) % log_frequency == 0 || epoch == epochs - 1) {
                int correct_predictions = 0;
                for (const auto& sample : training_data) {
                    vector<double> prediction = feedforward(sample.first);
                    int predicted_label = (prediction[0] > 0.5) ? 1 : 0;
                    if (predicted_label == static_cast<int>(sample.second[0])) {
                        correct_predictions++;
                    }
                }
                double accuracy = static_cast<double>(correct_predictions) / training_data.size() * 100.0;
                
                cout << "\r  Epoch " << setw(5) << epoch + 1 << "/" << epochs
                          << " -> Avg Loss: " << fixed << setprecision(4) << (total_loss / training_data.size())
                          << ", Accuracy: " << fixed << setprecision(2) << accuracy << "%" << flush;
            }
        }
        cout << endl;
    }

private:
    vector<double> get_layer_outputs(int layer_index) const {
        vector<double> outputs;
        for (const auto& neuron : layers[layer_index].neurons) {
            outputs.push_back(neuron.output);
        }
        return outputs;
    }
};

vector<pair<vector<double>, vector<double>>> generate_parity_data() {
    vector<pair<vector<double>, vector<double>>> data;
    for (int i = 0; i < 16; ++i) {
        vector<double> input(4);
        int sum = 0;
        for (int j = 0; j < 4; ++j) {
            input[j] = (i >> j) & 1;
            sum += static_cast<int>(input[j]);
        }
        vector<double> output = {static_cast<double>(sum % 2)};
        data.push_back({input, output});
    }
    return data;
}

int main() {
    srand(time(NULL));

    auto dataset = generate_parity_data();

    vector<int> hidden_layer_sizes = {1, 2, 4, 8, 16};
    vector<double> learning_rates = {0.1, 0.2, 0.3};
    const int epochs = 10000;

    vector<vector<double>> accuracy_chart(hidden_layer_sizes.size(), vector<double>(learning_rates.size()));

    for (size_t i = 0; i < hidden_layer_sizes.size(); ++i) {
        for (size_t j = 0; j < learning_rates.size(); ++j) {
            int z = hidden_layer_sizes[i];
            double eta = learning_rates[j];

            cout << "Training with z=" << z << ", eta=" << eta << "..." << endl;

            vector<int> architecture = {4, z, 1};
            MultiLayeredPerceptron mlp(architecture, eta);

            mlp.train(dataset, epochs);

            int correct_predictions = 0;
            for (const auto& sample : dataset) {
                vector<double> prediction = mlp.feedforward(sample.first);
                int predicted_label = (prediction[0] > 0.5) ? 1 : 0;
                if (predicted_label == static_cast<int>(sample.second[0])) {
                    correct_predictions++;
                }
            }
            accuracy_chart[i][j] = static_cast<double>(correct_predictions) / dataset.size() * 100.0;
            cout << "Final Accuracy: " << accuracy_chart[i][j] << "%" << endl << endl;
        }
    }

    cout << "--- Accuracy Chart ---" << endl;
    cout << left << setw(10) << "z \\ eta";
    for (double eta : learning_rates) {
        cout << setw(10) << fixed << setprecision(2) << eta;
    }
    cout << endl;

    for (size_t i = 0; i < hidden_layer_sizes.size(); ++i) {
        cout << left << setw(10) << hidden_layer_sizes[i];
        for (size_t j = 0; j < learning_rates.size(); ++j) {
            cout << setw(10) << fixed << setprecision(2) << accuracy_chart[i][j];
        }
        cout << endl;
    }

    return 0;
}
