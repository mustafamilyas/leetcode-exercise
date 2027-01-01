/**
 * The knows API is defined in the parent class Relation.
 * isBadVersion(version: number): boolean {
 *     ...
 * };
 */

var solution = function(isBadVersion: any) {

    return function(n: number): number {
        let left = 0;
        let right = Math.pow(2, 31) - 1;

        while(left < right) {
            const mid = Math.ceil((left + right) / 2)
            if(isBadVersion(mid)) {
                right = mid - 1;
            } else {
                left = mid + 1
            }
        }

        return isBadVersion(right) ? right : right + 1
    };
};