class Solution {
    public boolean canConstruct(String ransomNote, String magazine) {
        HashMap<Character, Integer> h = new HashMap<>();
        for(char ch : magazine.toCharArray())
            h.put(ch,h.getOrDefault(ch,0)+1);
        
        for(char ch : ransomNote.toCharArray())
        {
            if(!h.containsKey(ch) || h.get(ch)<1)
                return false;
            h.put(ch,h.get(ch)-1);
        }
        return true;
    }
}