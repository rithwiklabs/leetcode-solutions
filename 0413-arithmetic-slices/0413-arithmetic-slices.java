class Solution {
    public int numberOfArithmeticSlices(int[] nums) {
        int prev=0,count=0;
        for(int i =2;i<nums.length;i++)
        {
            if(nums[i]-nums[i-1] == nums[i-1]-nums[i-2])
            {
                prev++;
                count+=prev;
            }
            else
                prev=0;
        }
        return count;
    }
}