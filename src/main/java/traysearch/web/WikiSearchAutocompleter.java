package traysearch.web;

import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.io.InputStream;
import java.io.InputStreamReader;
import java.net.URI;
import java.net.URLEncoder;
import java.util.ArrayList;

import javax.swing.ButtonGroup;
import javax.swing.JMenu;
import javax.swing.JMenuItem;
import javax.swing.JRadioButtonMenuItem;

import org.json.JSONArray;
import org.json.JSONTokener;

import traysearch.Messages;
import traysearch.rsrc.Resources;

public class WikiSearchAutocompleter extends WebSearchAutocompleter
{
    public enum Language
    {
        en, es, de, fr, it, nl, pl
    }
    
    public static final int DEFAULT_MAX_RESULTS = 3;

    public static final Language DEFAULT_LANGUAGE = Language.en;
    
    public Language language = DEFAULT_LANGUAGE;

    public WikiSearchAutocompleter()
    {
        super("Wikipedia", DEFAULT_MAX_RESULTS, "w", Resources.WikiIcon);
    }

    public WebSearchSuggestion[] performSearchCompletion(String text, int maxResults)
    {
        try
        {
            URI url = new URI("https://" + language.name() + ".wikipedia.org/w/api.php?action=opensearch&search=" + 
                    URLEncoder.encode(text, "UTF-8"));
            
            JSONArray messageArray;

            try (InputStream is = url.toURL().openStream())
            {
                JSONTokener tokener = new JSONTokener(new InputStreamReader(is, "ISO-8859-1"));
                
                messageArray = new JSONArray(tokener);
            }
            
            JSONArray suggestionsArray  = messageArray.getJSONArray(1);
            JSONArray descriptionsArray = messageArray.getJSONArray(2);
            JSONArray linksArray        = messageArray.getJSONArray(3);
            
            if (suggestionsArray.length() == 0)
                return null;
            
            ArrayList<WebSearchSuggestion> searchResponse = new ArrayList<WebSearchSuggestion>();
            
            for (int i = 0; i < suggestionsArray.length() && searchResponse.size() < maxResults; i ++)
            {
                String suggestion  = suggestionsArray.getString(i);
                
                if (maxResults > 1 || suggestion.equalsIgnoreCase(text))
                {
                    searchResponse.add(new WebSearchSuggestion(
                            this.getPrefix(), suggestion, 
                            descriptionsArray.getString(i),
                            new URI(linksArray.getString(i)), 
                            Resources.WikiIcon));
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
    
    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        JMenu menu = (JMenu) super.getSystemTrayMenuItem();
        
        menu.addSeparator();
        
        ButtonGroup languagesRadioGroup = new ButtonGroup();
        
        for (final Language language : Language.values())
        {
            JRadioButtonMenuItem item = new JRadioButtonMenuItem(Messages.getString("TraySearch.Language." + language.name()));
            
            item.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    WikiSearchAutocompleter.this.language = language;
                    WikiSearchAutocompleter.this.cachedSuggestionsByText.clear();
                }
            });
            
            item.setSelected(WikiSearchAutocompleter.this.language == language);
            
            languagesRadioGroup.add(item);
            
            menu.add(item);
        }
        
        return menu;
    }

    public void setLanguage(Language language)
    {
        this.language = language;
    }

    public Language getLanguage()
    {
        return this.language;
    }
}
