#include <iostream>
#include <fstream>
#include <string>
#include <unordered_map>
#include <tuple>
#include <queue>

using namespace std;

int topNProd(priority_queue<tuple<int, int>> pq, int N) {
    int prod = 1;
    for (int i = 0; i < N; ++i) {
        auto& [fq, id] = pq.top();
        prod *= id;
        pq.pop();
    }
    return prod;
}

int main() {
    ifstream file("input.txt");

    if (!file.is_open()) {
        cerr << "Error opening file\n";
        return 1;
    }

    string line;
    unordered_map<string, int> freq;
    while (getline(file, line)) {
        if (freq.find(line) == freq.end()) {
            freq[line] = 0;
        }
        freq[line]++;
    }

    priority_queue<tuple<int, int>> maxHeap;
    priority_queue<tuple<int, int>> minHeap;

    for (auto& [id, fq] : freq) {
        maxHeap.push(make_tuple(fq, stoi(id)));
        minHeap.push(make_tuple(-fq, stoi(id)));
    }

    int prod1 = topNProd(maxHeap, 3);
    int prod2 = topNProd(minHeap, 3);


    cout << "Part one answer: " << prod1 << '\n';
    cout << "Part two answer: " << prod2 << '\n';

    return 0;
}