package traysearch.web;

import java.net.URI;
import java.net.URISyntaxException;
import javax.swing.JFrame;
import javax.swing.JMenuItem;

import traysearch.Autocompleter;
import traysearch.AutocompleterInterface;
import traysearch.Suggestion;

public class WebAutocompleter implements AutocompleterInterface
{
    @Override
    public String getPrefix()
    {
        return null;
    }

    @Override
    public void autocomplete(Autocompleter autocompleter, String text, JFrame parent)
    {
        text = text.trim();
        
        WebSuggestion suggestion = (WebSuggestion) this.validate(text, parent);
        
        if (suggestion != null)
        {
            autocompleter.publishSuggestions(suggestion);
            
            for (String domainSuffix : WebSuggestion.domainSuffixesForAutocompletion)
            {
                WebSuggestion dotComIzedSuggestion = WebSuggestion.dotComIze(text, suggestion.displayString, domainSuffix);
                
                if (dotComIzedSuggestion != null)
                    autocompleter.publishSuggestions(dotComIzedSuggestion);
            }            
        }
    }

    @Override
    public Suggestion validate(String text, JFrame parent)
    {
        text = text.trim();
        
        String textAslowerCase = text.toLowerCase();
        
        if (textAslowerCase.startsWith("www.") && textAslowerCase.length() > 8)
        {
            textAslowerCase = "http://" + textAslowerCase;
            text = "http://" + text;
        }
        else if (!textAslowerCase.startsWith("http://") &&
                !textAslowerCase.startsWith("https://"))
        {
            for (String domainSuffix : WebSuggestion.allDomainSuffixes)
            {
                if (text.endsWith(domainSuffix))
                {
                    textAslowerCase = "http://" + textAslowerCase;
                    text = "http://" + text;
                }
            }
        }
        
        if (!textAslowerCase.startsWith("http://") &&
            !textAslowerCase.startsWith("https://"))
            return null;
        
        try
        {
            URI url = new URI(text);
         
            return new WebSuggestion(text, url.toString(), url);
        }
        catch (URISyntaxException e)
        {
            // Do nothing
        }

        return null;
    }

    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        return null;
    }
}
