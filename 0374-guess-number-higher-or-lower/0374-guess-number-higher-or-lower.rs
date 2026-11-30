/** 
 * Forward declaration of guess API.
 * @param  num   your guess
 * @return 	     -1 if num is higher than the picked number
 *			      1 if num is lower than the picked number
 *               otherwise return 0
 * unsafe fn guess(num: i32) -> i32 {}
 */

impl Solution {
    unsafe fn guessNumber(n: i32) -> i32 {
        let mut l=1 as usize;
        let mut r=n as usize;
        while l<=r
        {
            let mut mid =l+(r-l)/2;
            if(guess(mid as i32)==1)
            {
                l=mid+1;
            }
            else if(guess(mid as i32)==-1)
            {
                r=mid-1;
            }
            else{
                return mid as i32;
            }
        }
        -1 as i32
    }
}