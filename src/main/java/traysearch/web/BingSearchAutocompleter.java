package traysearch.web;

import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.URI;
import java.net.URLEncoder;
import java.util.ArrayList;

import org.json.JSONArray;
import org.json.JSONTokener;

import traysearch.rsrc.Resources;

public class BingSearchAutocompleter extends WebSearchAutocompleter
{
    public static final int DEFAULT_MAX_RESULTS = 3;

    public BingSearchAutocompleter()
    {
        super("Bing", DEFAULT_MAX_RESULTS, "b", Resources.BingIcon);
    }

    public WebSearchSuggestion[] performSearchCompletion(String text, int maxResults)
    {
        try
        {
            ArrayList<WebSearchSuggestion> searchResponse = new ArrayList<WebSearchSuggestion>();
            
            if (maxResults > 0)
            {
                searchResponse.add(new WebSearchSuggestion(this.getPrefix(), text, 
                        new URI("https://www.bing.com/search?q=" + URLEncoder.encode(text, "UTF-8")), 
                        Resources.BingIcon));
    
                if (maxResults > 1)
                {
                    URI url = new URI("https://api.bing.com/osjson.aspx?query=" + 
                            URLEncoder.encode(text, "UTF-8"));
                    
                    JSONArray messageArray;
                    
                    try (InputStream is = url.toURL().openStream())
                    {
                        JSONTokener tokener = new JSONTokener(new InputStreamReader(is, "UTF-8"));
                        
                        messageArray = new JSONArray(tokener);
                    }
                        
                    JSONArray suggestionsArray = messageArray.getJSONArray(1);
                    
                    for (int i = 0; i < suggestionsArray.length() && searchResponse.size() < maxResults; i ++)
                    {
                        String suggestion = suggestionsArray.getString(i);
                        
                        if (!suggestion.equalsIgnoreCase(text))
                        {
                            searchResponse.add(new WebSearchSuggestion(this.getPrefix(), suggestion, 
                                    new URI("http://www.bing.com/search?q=" + URLEncoder.encode(suggestion, "UTF-8")), 
                                    Resources.BingIcon));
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
