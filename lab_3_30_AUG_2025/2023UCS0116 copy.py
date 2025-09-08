import torch
import torch.nn as nn
import torch.optim as optim
from sklearn.datasets import load_iris
from sklearn.model_selection import  train_test_split
from sklearn.preprocessing import StandardScaler
from sklearn.model_selection import KFold


import matplotlib.pyplot as plt


iris= load_iris()
X= iris.data
y= iris.target


scalar= StandardScaler()
X= scalar.fit_transform(X)
X=torch.tensor(X, dtype=torch.float32)
y=torch.tensor(y, dtype=torch.long)


X_train, X_test, y_train, y_test = train_test_split(X, y, test_size=0.2, random_state=7)

#model1 without overfitting with less parameters
class IrisNetSigmoid(nn.Module):
    def __init__(self):
        super(IrisNetSigmoid, self).__init__()
        self.hidden1=nn.Linear(4,8)
        self.hidden2=nn.Linear(8,6)
        self.output=nn.Linear(6,3)
        self.sigmoid=nn.Sigmoid()

    def forward(self,x):
        x=self.sigmoid(self.hidden1(x))
        x=self.sigmoid(self.hidden2(x))
        x=self.output(x)
        return x

#model2 with overfitting because of more parameters
class IrisNetSigmoid_of(nn.Module):
    def __init__(self):
        super(IrisNetSigmoid_of, self).__init__()
        self.layers = nn.Sequential(
            nn.Linear(4, 64),
            nn.Sigmoid(),
            nn.Linear(64, 64),
            nn.Sigmoid(),
            nn.Linear(64, 3)
        )

    def forward(self, x):
        return self.layers(x)
    




model = IrisNetSigmoid()
criterion = nn.CrossEntropyLoss()
optimizer = optim.Adam(model.parameters(), lr=0.01)

model_of = IrisNetSigmoid_of()
criterion_of = nn.CrossEntropyLoss()
optimizer_of = optim.Adam(model_of.parameters(), lr=0.01)

train_losses, test_losses = [], []
train_losses_of, test_losses_of = [], []

epochs =200

for epoch in range(epochs):

    outputs= model(X_train)
    loss= criterion(outputs, y_train)

    optimizer.zero_grad()
    loss.backward()
    optimizer.step()


    with torch.no_grad():
        train_loss= criterion(model(X_train), y_train).item()
        test_loss= criterion(model(X_test), y_test).item()

        train_losses.append(train_loss)
        test_losses.append(test_loss)


for epoch in range(epochs):
    outputs_of = model_of(X_train)
    loss_of = criterion_of(outputs_of, y_train)

    optimizer_of.zero_grad()
    loss_of.backward()
    optimizer_of.step()

    with torch.no_grad():
        train_loss_of = criterion_of(model_of(X_train), y_train).item()
        test_loss_of = criterion_of(model_of(X_test), y_test).item()

        train_losses_of.append(train_loss_of)
        test_losses_of.append(test_loss_of)

print(f"Without overfit: Train Loss: {train_loss:.4f}, Test Loss: {test_loss:.4f}")

print(f"With overfit: Train Loss: {train_loss_of:.4f}, Test Loss: {test_loss_of:.4f}")

plt.plot(train_losses, label='Train Loss')
plt.plot(test_losses, label='Test Loss')
plt.xlabel('Epochs')
plt.ylabel('Loss')
plt.title("Iris Dataset: Train vs Test Loss without Overfitting")
plt.legend()
plt.grid(True)
plt.show()


plt.plot(train_losses_of, label='Train Loss')
plt.plot(test_losses_of, label='Test Loss')
plt.xlabel('Epochs')
plt.ylabel('Loss')
plt.title("Iris Dataset: Train vs Test Loss with Overfitting")
plt.legend()
plt.grid(True)
plt.show()




# Overfitting Optimization


#model3 optimized for overfiting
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


for train_idx,val_idx in kf.split(X):
    X_train_kf, X_val_kf = X[train_idx], X[val_idx]
    y_train_kf, y_val_kf = y[train_idx], y[val_idx]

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

plt.plot(train_losses_no_overfit, label='Train Loss')
plt.plot(test_losses_no_overfit, label='Test Loss')
plt.xlabel('Epochs')
plt.ylabel('Loss')
plt.title("Iris Dataset: Train vs Test Loss with Overfitting Optimization")
plt.legend()
plt.grid(True)
plt.show()