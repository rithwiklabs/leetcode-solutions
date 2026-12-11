class Solution {
    public int minimumSumSubarray(List<Integer> nums, int l, int r) {
        int ans = Integer.MAX_VALUE;
        for(int i = 0; i < nums.size(); i++)
        {
            int temp = 0;
            for(int j = i; j < nums.size(); j++)
            {
                temp += nums.get(j);
                int len = j - i + 1;

                if(len >= l && len <= r && temp > 0)
                {
                    ans = Math.min(ans, temp);
                }
                if(len > r)
                    break;
            }
        }
        return ans == Integer.MAX_VALUE ? -1 : ans;
    }
}