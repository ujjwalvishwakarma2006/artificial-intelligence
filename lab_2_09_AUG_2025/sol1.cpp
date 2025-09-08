#include <bits/stdc++.h>

// Sigmoid activation function
double sigmoid(double x) {
    return 1. / (1 + exp(-x));
}

class Neuron {

    std::vector<double> weights;
    double bias;

public:

    /**
     * This default constructor is required because
     * we need to create a vector of Neuron objects
     * and C++ requires a default constructor if we want 
     * to use it to create a vector of Neuron objects
     */
    Neuron() = default;

    /**
     * Constructor to initialize the neuron
     * size is the number of inputs to the neuron
     * Initializes weights to zero and bias to zero
     */
    Neuron(int size) {
        weights = std::vector<double>(size, 0.);
        bias = 0.;
    }

    /**
     * Predicts the output of the neuron given an input vector
     * x is the input vector
     * Returns the output of the neuron after applying the 
     * sigmoid activation function
     */
    double predict(std::vector<double> x) {

        double output = bias;
        assert(x.size() == weights.size());

        for (int i = 0; i < weights.size(); ++i) {
            output += weights[i] * x[i];
        }

        return sigmoid(output);
    }

    /**
     * This is useful to know how many inputs the neuron expects
     * Returns the number of weights (inputs) to the neuron
     */
    int getSize() {
        return weights.size();
    }

    /**
     * Updates the weights and bias of the neuron
     * newWeights is a vector of new weights for the neuron
     * newBias is the new bias for the neuron
     */
    void updateWeights(std::vector<double> newWeights, double newBias) {
        assert(newWeights.size() == weights.size());
        weights = newWeights;
        bias = newBias;
    }

};

class Model {

    std::vector<std::vector<Neuron>> layers;

public:

    /**
     * Constructor to initialize the model with a given structure
     * neuronsInLayers is a vector of pairs where each pair contains
     * the number of neurons in that layer and the size of each neuron
     * Initializes each layer with the specified number of neurons
     * Each neuron is initialized with the specified size
     */
    Model(std::vector<std::pair<int, int>> neuronsInLayers) {

        for (auto p : neuronsInLayers) {

            int neuronCount = p.first; 
            int size = p.second;        
            auto layer = std::vector<Neuron>(neuronCount);

            for (auto &neuron : layer) {
                neuron = Neuron(size);
            }

            layers.push_back(layer);
        }
    }

    double dotProduct(const std::vector<double>& a, const std::vector<double>& b) {
        assert(a.size() == b.size());
        double result = 0.0;
        for (int i = 0; i < a.size(); ++i) {
            result += a[i] * b[i];
        }
        return result;
    }
    
    double lossFunction(const std::vector<double>& yTrue, const std::vector<double>& yPred) {
        assert(yTrue.size() == yPred.size());
        double loss = 0.0;
        for (int i = 0; i < yTrue.size(); ++i) {
            loss += (yTrue[i] - yPred[i]) * (yTrue[i] - yPred[i]);
        }
        return loss / yTrue.size();
    }

    /**
     * One complete forward plus backward pass of the model
     * This function is a placeholder and should be implemented
     * to perform one training step, including forward pass and backpropagation
     * It should update the weights of the neurons based on the input data
     * and the expected output.
     */
    void oneTrainingStep() {

    }

    void fit() {

    }

    void summary() {

        std::cout << "Model Summary:\n";

        for (int i = 0; i < layers.size(); ++i) {

            std::cout << "Layer " << i << ": " << layers[i].size() << " neurons with size " 
                    << layers[i][0].getSize() << "\n";
        }
        
    }
};

/**
 * Converts a number to its binary representation
 * num is the number to convert
 * nBits is the number of bits in the binary representation
 * Returns a vector of integers representing the binary digits
 */
std::vector<int> getBinaryRepresentation(int num, int nBits) {

    std::vector<int> result;

    for (int bit = 0; bit < nBits; ++bit) {
        result.push_back(num & 1);
        num = num >> 1;
    }

    reverse(result.begin(), result.end());
    return result;
}

/**
 * Generates a dataset of binary representations
 * n is the number of samples to generate
 * nBits is the number of bits in each binary representation
 * Returns a vector of vectors, where each inner vector is a binary representation
 */
std::vector<std::vector<int>> getDataset(int n, int nBits) {

    std::vector<std::vector<int>> dataset;

    for (int i = 0; i < n; ++i) {
        dataset.push_back(getBinaryRepresentation(i, nBits));
    }

    return dataset;
}

int main () {

    auto X = getDataset(16, 4);
    std::vector<int> y = {0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 1};

    Model model({{2, 4}, {1, 2}});

    model.summary();

    return 0;
}