class Solution {
    public int maximumGap(int[] nums) {
        if(nums.length<2)
            return 0;
        int maxdiff=0;
        Arrays.sort(nums);
        int idx=0;
        while(idx < nums.length-1)
        {
                idx++;
                int diff=nums[idx]-nums[idx-1];
                if(diff>maxdiff)
                {
                    maxdiff=diff;
                }
        }
        return maxdiff;
    }
}