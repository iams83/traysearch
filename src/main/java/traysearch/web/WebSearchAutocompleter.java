package traysearch.web;

import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.net.URI;
import java.util.TreeMap;

import javax.swing.ButtonGroup;
import javax.swing.Icon;
import javax.swing.JFrame;
import javax.swing.JMenu;
import javax.swing.JMenuItem;
import javax.swing.JRadioButtonMenuItem;

import org.json.JSONObject;

import traysearch.Autocompleter;
import traysearch.AutocompleterInterface;
import traysearch.Messages;
import traysearch.Suggestion;

abstract public class WebSearchAutocompleter implements AutocompleterInterface
{
    static public class WebSearchSuggestion extends WebSuggestion
    {
        public WebSearchSuggestion(String webSearchAutocompleterPrefix, String displayString, String hint, URI url, Icon icon)
        {
            super(webSearchAutocompleterPrefix + " " + displayString, hint, url, icon);
        }

        public WebSearchSuggestion(String webSearchAutocompleterPrefix, String displayString, URI url, Icon icon)
        {
            super(webSearchAutocompleterPrefix + " " + displayString, url, icon);
        }

        public WebSearchSuggestion(JSONObject o)
        {
            super(o);
        }
        
        @Override
        public JSONObject toJSON()
        {
            return super.toJSON();
        }
    }
    
    final private String searchEngineName;
    
    final private String prefix;
    
    final private Icon icon;
    
    private int maxResults = 0;
    
    final TreeMap<String,WebSearchSuggestion[]> cachedSuggestionsByText = new TreeMap<String,WebSearchSuggestion[]>(
            String.CASE_INSENSITIVE_ORDER);
    
    abstract public WebSearchSuggestion[] performSearchCompletion(String text, int maxResults);
       
    WebSearchAutocompleter(String searchEngineName, int defaultMaxResults, String prefix, Icon icon)
    {
        this.searchEngineName = searchEngineName;
        
        this.maxResults = defaultMaxResults;
        
        this.prefix = prefix;
        
        this.icon = icon;
        
        if (this.prefix == null || this.prefix.isEmpty())
            throw new AssertionError("All WebSearcheAutocompleter instances require a prefix: " + this.getClass().getName());
    }
    
    @Override
    public String getPrefix()
    {
        return this.prefix;
    }
    
    @Override
    public void autocomplete(Autocompleter autocompleter, String text, JFrame parent)
    {
        WebSearchSuggestion[] cachedSuggestion = this.cachedSuggestionsByText.get(text);
        
        if (cachedSuggestion != null)
        {
            autocompleter.publishSuggestions(cachedSuggestion);
            
            return;
        }
        
        WebSearchSuggestion[] result = performSearchCompletion(text, this.maxResults);
        
        if (result == null)
            return;

        this.cachedSuggestionsByText.put(text, result);
        
        autocompleter.publishSuggestions(result);
    }

    @Override
    public Suggestion validate(String text, JFrame parent)
    {
        WebSearchSuggestion[] suggestions = this.cachedSuggestionsByText.get(text);
        
        if (suggestions == null || suggestions.length == 0)
            return null;
        
        return suggestions[0];
    }

    class SetMaxResultsRadioMenuItem extends JRadioButtonMenuItem
    {
        final private int results;
        
        public SetMaxResultsRadioMenuItem(String name, int results)
        {
            super(name);
            
            this.results = results;
            
            this.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    WebSearchAutocompleter.this.maxResults = SetMaxResultsRadioMenuItem.this.results;
                    WebSearchAutocompleter.this.cachedSuggestionsByText.clear();
                }
            });
        }

        @Override
        public boolean isSelected()
        {
            return WebSearchAutocompleter.this.maxResults == this.results;
        }
    }
    
    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        JMenu menu = new JMenu(Messages.getString("TraySearch.WebSearch.Configure").replaceAll("#1", this.searchEngineName));
        
        menu.setIcon(this.icon);
        
        ButtonGroup maxResultsRadioGroup = new ButtonGroup();
        
        for (JMenuItem item : new JMenuItem[]
            {
                new SetMaxResultsRadioMenuItem(Messages.getString("TraySearch.WebSearch.Disable"), 0),
                new SetMaxResultsRadioMenuItem(Messages.getString("TraySearch.WebSearch.Enable1"), 1),
                new SetMaxResultsRadioMenuItem(Messages.getString("TraySearch.WebSearch.Enable2"), 2),
                new SetMaxResultsRadioMenuItem(Messages.getString("TraySearch.WebSearch.Enable3"), 3),
                new SetMaxResultsRadioMenuItem(Messages.getString("TraySearch.WebSearch.EnableAll"), 100),
            })
        {
            maxResultsRadioGroup.add(item);
            
            menu.add(item);
        }
        
        return menu;
    }

    public void setMaxResults(int maxResults)
    {
        this.maxResults = maxResults;
    }

    public int getMaxResults()
    {
        return this.maxResults;
    }
}
