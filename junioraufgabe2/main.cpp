#include <bit>
#include <chrono>
#include <fstream>
#include <iostream>
#include <sstream>
#include <vector>

using namespace std;

using ll = long long;

/// trailing zeros
ll S(ll x) {
    // O(1) bit solution:
    return x ? __builtin_ctzll(x) : 0;

    // O(log(x)) solution:
    // return !x || x % 2 ? 0 : 1 + S(x / 2);
}

void solve(string);

int main() {
    auto start_time = chrono::steady_clock::now();

    for (int i = 1; i <= 6; i++) {
        string f = string("input/spenden0") + to_string(i) + ".txt";
        cout << f << endl;
        solve(f);
    }

    auto end_time = chrono::steady_clock::now();

    auto elapsed = chrono::duration<double>(end_time - start_time);

    cout << "Execution time: " << elapsed.count() << " seconds\n";
}

void solve(string filename) {
    // read from file
    ifstream file(filename);
    ll n;
    file >> n;
    // map index -> id letter
    vector<char> ids(n);
    vector<ll> votes(n);
    for (int i = 0; i < n; i++) {
        file >> ids[i];
        file >> votes[i];
    }

    // --- ALGORITHM ---
    bool progress = true;
    while (progress) {
        progress = false;

        for (int i = 0; i < votes.size(); i++) {
            for (int j = 0; j < votes.size(); j++) {
                if (i == j) {
                    // can't transfer votes to yourself
                    continue;
                }

                for (ll x = 1; x < votes[i]; x++) {
                    // try send x votes from i to j
                    if (S(votes[i] - x) > S(votes[i]) && S(votes[j] + x) > S(votes[j])) {
                        // money for projects i and j has strictly increased
                        // => greedily accept this donation
                        votes[i] -= x;
                        votes[j] += x;
                        cout << ids[i] << " " << ids[j] << " " << x << endl;
                        progress = true;
                        break;
                    }
                }
            }
        }
    }

    // print final votes
    for (int i = 0; i < votes.size(); i++) {
        cout << ids[i] << " " << votes[i] << " " << S(votes[i]) * 100 << endl;
    }
}
