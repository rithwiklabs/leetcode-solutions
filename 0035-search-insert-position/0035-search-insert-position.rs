impl Solution {
    pub fn search_insert(nums: Vec<i32>, target: i32) -> i32 {
        let mut l: isize=0 ;
        let mut r: isize=nums.len() as isize -1;
        while l<=r
        {
            let mid=(l+(r-l)/2);
            if nums[mid as usize]==target
            {
                return mid as i32;
            }
            if nums[mid as usize]>target
            {
                r=mid-1;
            }
            else{
                l=mid+1;
            }
        }
        return l as i32;
    }
}