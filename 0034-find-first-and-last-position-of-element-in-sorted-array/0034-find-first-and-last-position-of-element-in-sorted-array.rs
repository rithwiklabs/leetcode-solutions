impl Solution {
    pub fn search_range(nums: Vec<i32>, target: i32) -> Vec<i32> {
        let mut res: Vec<i32> = vec![-1,-1];
        let mut l: isize=0;
        let mut h=nums.len() as isize -1;
        while(l<=h)
        {
            let mid=l+(h-l)/2;
            if nums[mid as usize]==target
            {
                res[0]=mid as i32;
                h=mid-1;
            }
            else if nums[mid as usize] > target {
                h=mid-1;
            }
            else{
                l=mid+1;
            } 
        }
        l=0; h=nums.len() as isize -1;
        while(l<=h)
        {
            let mid=l+(h-l)/2;
            if nums[mid as usize]==target
            {
                res[1]=mid as i32;
                l=mid+1;
            }
            else if nums[mid as usize] > target {
                h=mid-1;
            }
            else {
                l=mid+1;
            }
        }
        return res;
    }
}