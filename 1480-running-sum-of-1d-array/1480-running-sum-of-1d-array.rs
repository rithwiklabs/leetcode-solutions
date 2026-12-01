impl Solution {
    pub fn running_sum(nums: Vec<i32>) -> Vec<i32> {
        let len = nums.len();
        let mut total = 0;
        let mut arr: Vec<i32> = vec![0;len];
        for i in 0..len
        {
            total+=nums[i];
            arr[i]=total;
        }
        return arr;
    }
}