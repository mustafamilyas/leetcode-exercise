function longestSubarray(nums: number[]): number {
    const dp = new Array(nums.length).fill(1);
    let maxCount = 1;
    for(let i = 1; i < nums.length; i++) {
        if(nums[i] >= nums[i - 1]) dp[i] = dp[i - 1] + 1;
    }
    for(let i = 1; i < dp.length; i++) {
        if(dp[i - 1] >= dp[i]) {
            maxCount = Math.max(maxCount, dp[i - 1] + 1);
        } else {
            // [ 1, 2, 1, 2, 3, 4 ]
            if(i - dp[i] >= 0) {
                let target = i - dp[i] - 1;
                let start = i - dp[i] + 1;
                if(target >= 0 && nums[start] >= nums[target]) {
                    maxCount = Math.max(maxCount, dp[i] + dp[target] + 1);
                } else if (nums[start + 1] >= nums[target + 1]) {
                    maxCount = Math.max(maxCount, dp[i] + dp[target + 1]);
                } else {
                    maxCount = Math.max(maxCount, dp[i] + 1);
                }
            } else {
                maxCount = Math.max(maxCount, dp[i]);
            }
        }
    }
    return maxCount;
};


/*
[1,10,1,2,3,4]


*/