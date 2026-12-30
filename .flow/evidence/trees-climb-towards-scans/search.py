"""The search that `climb.py` steers: numbers from 0 to 1, lower is better."""

import numpy as np


class Search:
    """Covariance matrix adaptation: draws round a middle, moves it to the best
    draws and learns which rows move together."""

    def __init__(self, middle, step, seed, draws):
        self.n, self.m, self.step = len(middle), np.array(middle), step
        self.rng, self.draws = np.random.default_rng(seed), draws
        half = draws // 2
        w = np.log(half + 0.5) - np.log(np.arange(1, half + 1))
        self.w, n = w / w.sum(), self.n
        self.mu = 1 / (self.w**2).sum()
        self.cs = (self.mu + 2) / (n + self.mu + 5)
        self.cc = (4 + self.mu / n) / (n + 4 + 2 * self.mu / n)
        self.c1 = 2 / ((n + 1.3) ** 2 + self.mu)
        self.cm = min(1 - self.c1, 2 * (self.mu - 2 + 1 / self.mu) / ((n + 2) ** 2 + self.mu))
        self.C, self.ps, self.pc, self.round = np.eye(n), np.zeros(n), np.zeros(n), 0

    def ask(self):
        d, self.B = np.linalg.eigh(self.C)
        self.D = np.sqrt(np.maximum(d, 1e-12))
        y = self.rng.standard_normal((self.draws, self.n)) * self.D @ self.B.T
        return np.clip(self.m + self.step * y, 0, 1)

    def tell(self, x, losses):
        self.round += 1
        n, y = self.n, (x[np.argsort(losses)[: len(self.w)]] - self.m) / self.step
        go = self.w @ y
        self.m = self.m + self.step * go
        white = self.B @ ((self.B.T @ go) / self.D)
        self.ps = (1 - self.cs) * self.ps + np.sqrt(self.cs * (2 - self.cs) * self.mu) * white
        usual = np.sqrt(n) * (1 - 1 / (4 * n) + 1 / (21 * n * n))
        size = np.linalg.norm(self.ps)
        still = size / np.sqrt(1 - (1 - self.cs) ** (2 * self.round)) < (1.4 + 2 / (n + 1)) * usual
        self.pc = (1 - self.cc) * self.pc + still * np.sqrt(self.cc * (2 - self.cc) * self.mu) * go
        self.C = (1 - self.c1 - self.cm) * self.C + self.c1 * np.outer(self.pc, self.pc)
        self.C += self.cm * (y.T * self.w) @ y
        self.step *= np.exp(min(1, self.cs / (0.5 + self.cs) * (size / usual - 1)))
        self.step = min(self.step, 0.4)
