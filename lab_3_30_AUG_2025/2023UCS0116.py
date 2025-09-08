import torch
import torch.nn as nn
import torch.optim as optim
from sklearn.datasets import load_iris
from sklearn.model_selection import KFold, train_test_split
from sklearn.preprocessing import StandardScaler
import matplotlib.pyplot as plt

iris = load_iris()
X = iris.data 
y = iris.target

print(X[0].shape)
print(y[0].shape)

scaler = StandardScaler()
scaler.fit_transform(X)

X = torch.tensor(X, dtype=torch.float32)
y = torch.tensor(y, dtype=torch.long)

X_train, X_test, y_train, y_test = train_test_split(X, y, test_size=0.2, random_state=7)

# class IrisNetSigmoid(nn.Module):
#     def __init__(self, *args, **kwargs):
#         super(IrisNetSigmoid, self).__init__()
#         self.layers = nn.Sequential(
#             nn.Linear(in_features=4, out_features=8),
#             nn.Sigmoid(),
#             nn.Linear(in_features=8, out_features=6),
#             nn.Sigmoid(),
#             nn.Linear(in_features=6, out_features=3)
#         )

#     def forward(self, x):
#         return self.layers(x)

# model = IrisNetSigmoid()
# criterion = nn.CrossEntropyLoss()
# optimizer = optim.Adam(model.parameters(), lr=0.01)

# train_losses, test_losses = [], []

# epochs = 200
# for epoch in range(epochs):
#     # Forward Pass
#     outputs = model(X_train)
#     loss = criterion(outputs, y_train)

#     # Backward Pass
#     optimizer.zero_grad()
#     loss.backward()
#     optimizer.step()

#     with torch.no_grad():
#         train_loss = criterion(model(X_train), y_train).item()
#         test_loss = criterion(model(X_test), y_test).item()
#         train_losses.append(train_loss)
#         test_losses.append(test_loss)

# plt.figure()
# plt.plot(train_losses, label="Train Loss", linewidth=2)
# plt.plot(test_losses, label="Test Loss", linewidth=2)
# plt.xlabel("Epoch")
# plt.ylabel("Loss")
# plt.title("Iris Dataset : Train vs Test Loss")
# plt.legend()
# plt.grid(True)
# plt.show()
# plt.close()

class IrisNetSigmoidOF(nn.Module):
    def __init__(self, *args, **kwargs):
        super(IrisNetSigmoidOF, self).__init__()
        self.layers = nn.Sequential(
            nn.Linear(in_features=4, out_features=64),
            nn.Sigmoid(),
            nn.Linear(in_features=64, out_features=64),
            nn.Sigmoid(),
            nn.Linear(in_features=64, out_features=3)
        )

    def forward(self, x):
        return self.layers(x)

model2 = IrisNetSigmoidOF()
criterion2 = nn.CrossEntropyLoss()
optimizer2 = optim.Adam(model2.parameters(), lr=0.01)

train_losses, test_losses = [], []

epochs = 200
for epoch in range(epochs):
    # Forward Pass
    outputs = model2(X_train)
    loss = criterion2(outputs, y_train)

    # Backward Pass
    optimizer2.zero_grad()
    loss.backward()
    optimizer2.step()

    with torch.no_grad():
        train_loss = criterion2(model2(X_train), y_train).item()
        test_loss = criterion2(model2(X_test), y_test).item()
        train_losses.append(train_loss)
        test_losses.append(test_loss)

plt.figure()
plt.plot(train_losses, label="Train Loss", linewidth=2)
plt.plot(test_losses, label="Test Loss", linewidth=2)
plt.xlabel("Epoch")
plt.ylabel("Loss")
plt.title("Iris Dataset (Overfitting): Train vs Test Loss")
plt.legend()
plt.grid(True)
plt.show()
plt.close()



class IrisNetSigmoid_no_overfit(nn.Module):
    def __init__(self):
        super(IrisNetSigmoid_no_overfit, self).__init__()
        self.layers = nn.Sequential(
            nn.Linear(4, 64),
            nn.Dropout(0.5),
            nn.Sigmoid(),
            nn.Linear(64, 64),
            nn.Dropout(0.5),
            nn.Sigmoid(),
            nn.Linear(64, 3)
        )

    def forward(self, x):
        return self.layers(x)
    


model_no_overfit = IrisNetSigmoid_no_overfit()
criterion_no_overfit = nn.CrossEntropyLoss()
optimizer_no_overfit = optim.Adam(model_no_overfit.parameters(), lr=0.01)

kf = KFold(n_splits=5, shuffle=True, random_state=7)

train_losses_no_overfit, test_losses_no_overfit = [], []

epochs = 40

X_train=X
y_train=y

for train_idx,val_idx in kf.split(X_train):
    X_train_kf, X_val_kf = X_train[train_idx], X_train[val_idx]
    y_train_kf, y_val_kf = y_train[train_idx], y_train[val_idx]

    for epoch in range(epochs):
        outputs= model_no_overfit(X_train_kf)
        loss= criterion_no_overfit(outputs, y_train_kf)

        optimizer_no_overfit.zero_grad()
        loss.backward()
        optimizer_no_overfit.step()


        with torch.no_grad():
            train_loss= criterion_no_overfit(model_no_overfit(X_train_kf), y_train_kf).item()
            test_loss= criterion_no_overfit(model_no_overfit(X_val_kf), y_val_kf).item()

            train_losses_no_overfit.append(train_loss)
            test_losses_no_overfit.append(test_loss)

plt.figure()
plt.plot(train_losses_no_overfit, label='Train Loss')
plt.plot(test_losses_no_overfit, label='Test Loss')
plt.xlabel('Epochs')
plt.ylabel('Loss')
plt.title("Iris Dataset (Regularization): Train vs Test Loss")
plt.legend()
plt.show()
plt.close()