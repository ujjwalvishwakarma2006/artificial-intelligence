#include <bits/stdc++.h>

double LEARNING_RATE = 0.1;

double dotProduct(const std::vector<double>& w, const std::vector<int>& x) {
    double result = 0;
    for (int i = 0; i < x.size(); ++i) {
        result += w[i] * x[i];
    }
    return result;
}

class Perceptron {
    std::vector<double> w;
    double b;

public:
    Perceptron() {
        w = std::vector<double>(4, 0.0);  
        b = -0.5;  
    }

    std::vector<int> loss(std::vector<int>& y, std::vector<int>& y_hat) {
        std::vector<int> error(y.size());
        for (int i = 0; i < y.size(); ++i) {
            error[i] = y[i] - y_hat[i];
        }
        return error;
    }

    bool oneTrainingStep(std::vector<std::vector<int>>& X, std::vector<int>& y) {
        bool anyError = false;
        for (int i = 0; i < X.size(); ++i) {
            double activation = dotProduct(w, X[i]) + b;
            int prediction = (activation > 0) ? 1 : 0;
            int error = y[i] - prediction;
            if (error != 0) {
                for (int j = 0; j < w.size(); ++j) {
                    w[j] = w[j] + LEARNING_RATE * error * X[i][j];
                }
                b = b + LEARNING_RATE * error;
                anyError = true;
            }
        }
        return anyError;
    }

    void fit(std::vector<std::vector<int>>& X, std::vector<int>& y, int epochs = 10) {
        for (int epoch = 0; epoch < epochs; ++epoch) {
            if (!oneTrainingStep(X, y)) break;
        }
    }

    std::vector<int> predict(std::vector<std::vector<int>>& X) {
        std::vector<int> predictions(X.size());
        for (int i = 0; i < X.size(); ++i) {
            double activation = dotProduct(w, X[i]) + b;
            predictions[i] = (activation > 0) ? 1 : 0;
        }
        return predictions;
    }

    void weights() {
        std::cout << "Weights: [";
        for (int i = 0; i < w.size(); ++i) {
            std::cout << w[i];
            if (i < w.size() - 1) std::cout << ", ";
        }
        std::cout << "]\n";
        std::cout << "Bias: " << b << "\n";
    }
};

std::vector<int> getBinaryRep(int num) {
    std::vector<int> binaryRep(4, 0);
    for (int i = 0; i < 4; ++i) {
        binaryRep[3 - i] = num & 1;
        num = num >> 1;
    }
    return binaryRep;
}

int main() {
    std::vector<std::vector<int>> X;
    std::vector<int> y;
    
    for (int i = 0; i <= 15; ++i) {
        std::vector<int> binaryRep = getBinaryRep(i);
        X.push_back(binaryRep);
        
        int value = 8 * binaryRep[3] + 4 * binaryRep[2] + 2 * binaryRep[1] + binaryRep[0];
        y.push_back(i > 12 ? 1 : 0);
    }
    
    std::cout << "Dataset:\n";
    for (int i = 0; i < X.size(); ++i) {
        std::cout << "[" << X[i][0] << ", " << X[i][1] << ", " << X[i][2] << ", " << X[i][3] << "] -> " << y[i] << "\n";
    }
    std::cout << "\n";

    Perceptron model;
    model.fit(X, y, 30);
    
    std::cout << "Final model parameters:\n";
    model.weights();
    std::cout << "\n";

    auto predictions = model.predict(X);
    
    std::cout << "Predictions:\n";
    for (int i = 0; i < X.size(); ++i) {
        std::cout << "[" << X[i][0] << ", " << X[i][1] << ", " << X[i][2] << ", " << X[i][3] << "] -> " << predictions[i] << ", Actual: " << y[i];
        if (predictions[i] != y[i]) std::cout << " (ERROR)";
        std::cout << "\n";
    }

    return 0;
}