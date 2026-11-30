// The API isBadVersion is defined for you.
// isBadVersion(version:i32)-> bool;
// to call it use self.isBadVersion(version)

impl Solution {
    pub fn first_bad_version(&self, n: i32) -> i32 {
		let mut l: isize=0;
        let mut r:isize=n as isize;
        while l<=r
        {
            let mid=(l+(r-l)/2);
            if(self.isBadVersion(mid as i32))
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