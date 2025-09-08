import numpy as np
from sklearn.neural_network import MLPClassifier as mlpc
from sklearn.metrics import accuracy_score as acc_s
from sklearn.exceptions import ConvergenceWarning
import warnings

d_points = np.array([[i, j, k, l] for i in range(2) for j in range(2) for k in range(2) for l in range(2)])
l_ables = np.array([(d_points[i][0] + d_points[i][1] + d_points[i][2] + d_points[i][3]) % 2 for i in range(16)])

h_layer_cfgs = [1, 2, 4, 8, 16]
l_rate_cfgs = [0.1, 0.2, 0.3]

final_scores = [[0 for _ in range(len(l_rate_cfgs))] for _ in range(len(h_layer_cfgs))]

warnings.filterwarnings("ignore", category=ConvergenceWarning)

for h_cfg in h_layer_cfgs:
    for l_cfg in l_rate_cfgs:
        the_model = mlpc(
            hidden_layer_sizes=(h_cfg,),
            activation='logistic',
            solver='sgd',
            learning_rate_init=l_cfg,
            batch_size=1,
            max_iter=10000,
            momentum=0.0,
            alpha=0.0,
            random_state=7,
            n_iter_no_change=10000
        )
        
        the_model.fit(d_points, l_ables)
        
        model_preds = the_model.predict(d_points)
        
        current_score = acc_s(l_ables, model_preds)
        final_scores[h_layer_cfgs.index(h_cfg)][l_rate_cfgs.index(l_cfg)] = current_score
        
        print(f"  h: {h_cfg:<2}, l: {l_cfg:.1f} -> Score: {current_score:.2%}, Loss: {the_model.loss_:.4f}")
    print()

print("\np--- Final Score Board ---")
print("h/l   |  0.1   |  0.2   |  0.3   |")
print("------|--------|--------|--------|")
for i in range(len(h_layer_cfgs)):
    print(f"{h_layer_cfgs[i]:<4}  |", end="")
    for j in range(len(l_rate_cfgs)):
        print(f" {final_scores[i][j]:<6.2%} |", end="")
    print()

