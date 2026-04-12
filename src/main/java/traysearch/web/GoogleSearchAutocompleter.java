package traysearch.web;

import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.URI;
import java.net.URLEncoder;
import java.util.ArrayList;

import org.json.JSONArray;
import org.json.JSONTokener;

import traysearch.rsrc.Resources;

public class GoogleSearchAutocompleter extends WebSearchAutocompleter
{
    public static final int DEFAULT_MAX_RESULTS = 3;

    public GoogleSearchAutocompleter()
    {
        super("Google", DEFAULT_MAX_RESULTS, "g", Resources.GoogleIcon);
    }

    public WebSearchSuggestion[] performSearchCompletion(String text, int maxResults)
    {
        try
        {
            ArrayList<WebSuggestion> searchResponse = new ArrayList<WebSuggestion>();
            
            if (maxResults > 0)
            {
                searchResponse.add(new WebSearchSuggestion(this.getPrefix(), text, 
                        new URI("https://www.google.com/search?q=" + URLEncoder.encode(text, "UTF-8")), 
                        Resources.GoogleIcon));
    
                if (maxResults > 1)
                {
                    URI url = new URI("https://suggestqueries.google.com/complete/search?client=firefox&output=toolbar&q=" + 
                            URLEncoder.encode(text, "UTF-8"));
        
                    JSONArray messageArray;
                    
                    try (InputStream is = url.toURL().openStream())
                    {
                        JSONTokener tokener = new JSONTokener(new InputStreamReader(is, "ISO-8859-1"));
                        
                        messageArray = new JSONArray(tokener);
                    }
                    
                    JSONArray suggestionsArray = messageArray.getJSONArray(1);
                    
                    for (int i = 0; i < suggestionsArray.length() && searchResponse.size() < maxResults; i ++)
                    {
                        String suggestion = suggestionsArray.getString(i);
                        
                        if (!suggestion.equalsIgnoreCase(text))
                        {
                            searchResponse.add(new WebSearchSuggestion(this.getPrefix(), suggestion,
                                    new URI("https://www.google.es/search?q=" + URLEncoder.encode(suggestion, "UTF-8")), 
                                    Resources.GoogleIcon));
                        }
                    }
                }
            }
            
            return searchResponse.toArray(new WebSearchSuggestion[0]);
        }
        catch (Throwable e)
        {
            e.printStackTrace(System.err);
            
            return null;
        }
    }
}
