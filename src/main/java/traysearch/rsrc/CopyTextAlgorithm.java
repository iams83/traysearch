package traysearch.rsrc;

import java.util.ArrayList;

public enum CopyTextAlgorithm
{
    LowerCase(new CopyTextModeIfz()
    {
        @Override
        public String transformText(String text)
        {
            return text.toLowerCase();
        }
    }),

    UpperCase(new CopyTextModeIfz()
    {
        @Override
        public String transformText(String text)
        {
            return text.toUpperCase();
        }
    }),

    LowerCamelCase(new CopyTextModeIfz()
    {
        @Override
        public String transformText(String text)
        {
            return camelCase(text, false);
        }
    }),

    UpperCamelCase(new CopyTextModeIfz()
    {
        @Override
        public String transformText(String text)
        {
            return camelCase(text, true);
        }
    }),

    LowerUnderscores(new CopyTextModeIfz()
    {
        @Override
        public String transformText(String text)
        {
            return underscores(text).toLowerCase();
        }
    }),

    UpperUnderscores(new CopyTextModeIfz()
    {
        @Override
        public String transformText(String text)
        {
            return underscores(text).toUpperCase();
        }
    }),
    
    CString(new CopyTextModeIfz() 
    {
        @Override
        public String transformText(String text)
        {
            return "\"" + text.replaceAll("\\\\", "\\\\\\\\").replaceAll("\"", "\\\\\"") + "\"";
        }
    });
    
    interface CopyTextModeIfz
    {
        String transformText(String text);
    }

    final public CopyTextModeIfz algorithm;
    
    CopyTextAlgorithm(CopyTextModeIfz algorithm)
    {
        this.algorithm = algorithm;
    }

    static private String underscores(String text)
    {            
        StringBuffer outText = new StringBuffer();
    
        boolean firstWord = true;
        
        for (String word : separateWords(text))
        {
            if (!firstWord)
                outText.append('_');
            
            for (char c : word.toCharArray())
                outText.append(c);
            
            firstWord = false;
        }
        
        return outText.toString();

    }

    static private String camelCase(String text, boolean capitalLetter)
    {
        StringBuffer outText = new StringBuffer();
        
        boolean firstWord = true;
        
        for (String word : separateWords(text))
        {
            boolean first = true;
            
            for (char c : word.toCharArray())
            {
                if (first && (capitalLetter || !firstWord))
                    outText.append(Character.toUpperCase(c));
                else
                    outText.append(Character.toLowerCase(c));
                
                first = false;
            }
            
            firstWord = false;
        }
        
        return outText.toString();
    }
    
    static public int countWords(String text)
    {
        return separateWords(text).size();
    }
    
    static private ArrayList<String> separateWords(String text)
    {
        ArrayList<String> words = new ArrayList<String>();
        
        StringBuffer currentWord = new StringBuffer();
        
        for (char c : text.trim().toCharArray())
        {
            if (Character.isAlphabetic(c))
                currentWord.append(c);
            
            else 
            {
                if (currentWord.length() > 0)
                    words.add(currentWord.toString());
                
                if (Character.isJavaIdentifierPart(c))
                    words.add(String.valueOf(c));
                
                currentWord.setLength(0);
            }
        }
        
        if (currentWord.length() > 0)
            words.add(currentWord.toString());
        
        return words;
    }
}

