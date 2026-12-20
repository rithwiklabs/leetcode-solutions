class Solution {
    public long subArrayRanges(int[] nums) {
        long ans = 0;
        for(int i=0;i<nums.length;i++)
        {
            int l=nums[i],h=nums[i];
            for(int j=i+1;j<nums.length;j++)
            {
                l=Math.min(l,nums[j]);
                h=Math.max(h,nums[j]);
                ans+=h-l;
            }
        }
        return ans;
    }
}