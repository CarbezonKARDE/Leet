class Solution {
public:
    int firstBadVersion(int n) {
        int a = 1, b = n;
        while (a < b) {
            int mid = a + (b - a) / 2;
            if (isBadVersion(mid)) {
                b = mid;
            } else {
                a = mid + 1;
            }
        }
        return a;
    }
};
