impl Solution {
    pub fn search(nums: Vec<i32>, target: i32) -> i32 {
        let mut l=0;
        let mut r = nums.len()-1;
        while l<=r
        {
            let mid: usize =l+((r-l)/2);
            if nums[mid]==target
            {
                return mid as i32;
            }
            if nums[mid]>=nums[l]
            {
                if nums[l]<=target && target<nums[mid]
                {
                    r=mid-1;
                }
                else{
                    l=mid+1;
                }
            }
            else
            {
                if nums[mid]<target && target<=nums[r]
                {
                    l=mid+1;
                }
                else
                {
                    r=mid-1;
                }
            }
        }
        -1
    }
}