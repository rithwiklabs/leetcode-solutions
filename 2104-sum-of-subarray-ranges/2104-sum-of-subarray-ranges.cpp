class Solution {
public:
    long long subArrayRanges(vector<int>& nums) {
        long ans=0;
        for(int i=0;i<nums.size();i++)
        {
            int l=nums[i],h=nums[i];
            for(int j=i+1;j<nums.size();j++)
            {
                l=std::min(l,nums[j]);
                h=std::max(h,nums[j]);
                ans+=h-l;
            }
        }
        return ans;
    }
};