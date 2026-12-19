#include <cstdint>
#include <iostream>
#include <string>

int main() {
    std::ios::sync_with_stdio(false);
    std::cin.tie(nullptr);
    std::string line;
    std::getline(std::cin, line);
    const int64_t count = std::stoll(line);
    int64_t total = 0;
    for (int64_t i = 0; i < count; ++i) {
        std::getline(std::cin, line);
        const auto comma = line.find(',');
        const auto track = line.substr(0, comma);
        const int64_t ms = std::stoll(line.substr(comma + 1));
        if (track == "São Paulo" && ms < 90000) total += ms;
    }
    std::cout << total << '\n';
}
