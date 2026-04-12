package traysearch;

import java.util.ArrayList;
import java.util.Arrays;
import java.util.Collection;
import java.util.Collections;
import java.util.List;
import java.util.Map;
import java.util.TreeMap;

import javax.swing.DefaultListModel;
import javax.swing.JFrame;
import javax.swing.JMenuItem;
import javax.swing.ListModel;
import javax.swing.SwingWorker;

import traysearch.calc.CalculatorAutocompleter;
import traysearch.file.FileAutocompleter;
import traysearch.file.FileShortcutsAutocompleter;
import traysearch.geomni.GeomniAutocompleter;
import traysearch.rsrc.Resources;
import traysearch.text.CopyTextAutocompleter;
import traysearch.text.HelpAutocompleter;
import traysearch.web.BingSearchAutocompleter;
import traysearch.web.GoogleSearchAutocompleter;
import traysearch.web.WebAutocompleter;
import traysearch.web.WebShortcutsAutocompleter;
import traysearch.web.WikiSearchAutocompleter;

public class AutocompleterWorker extends SwingWorker<Void, Suggestion> implements Autocompleter
{
    static final private int MAX_SUGGESTIONS_COUNT = 100;
    
    static private volatile int currentN;

    final static public FileShortcutsAutocompleter fileShortcutsAutocompleter = new FileShortcutsAutocompleter();
    final static public FileAutocompleter          fileAutocompleter          = new FileAutocompleter();
    final static public WebShortcutsAutocompleter  webShortcutsAutocompleter  = new WebShortcutsAutocompleter();
    final static public WebAutocompleter           webAutocompleter           = new WebAutocompleter();
    final static public CalculatorAutocompleter    calculatorAutocompleter    = new CalculatorAutocompleter();
    final static public GoogleSearchAutocompleter  googleSearchAutocompleter  = new GoogleSearchAutocompleter();
    final static public BingSearchAutocompleter    bingSearchAutocompleter    = new BingSearchAutocompleter();
    final static public WikiSearchAutocompleter    wikiSearchAutocompleter    = new WikiSearchAutocompleter();
    final static public CopyTextAutocompleter      copyTextAutocompleter      = new CopyTextAutocompleter();
    final static public HelpAutocompleter          helpAutocompleter          = new HelpAutocompleter();
    final static public GeomniAutocompleter        geomniAutocompleter        = new GeomniAutocompleter();
    final static public ExitAutocompleter          exitAutocompleter          = new ExitAutocompleter();

    private static Map<String, AutocompleterInterface> autocompletersByPrefix;
    
    private static Collection<AutocompleterInterface> autocompletersWithNoPrefix;
    
    private static Collection<AutocompleterInterface> allAutocompleters;

    static
    {
        AutocompleterInterface[] genericAutocompleters = new AutocompleterInterface[]
                {
                    AutocompleterWorker.fileShortcutsAutocompleter,
                    AutocompleterWorker.fileAutocompleter,
                    AutocompleterWorker.calculatorAutocompleter,
                    AutocompleterWorker.webShortcutsAutocompleter,
                    AutocompleterWorker.webAutocompleter,
                    AutocompleterWorker.googleSearchAutocompleter,
                    AutocompleterWorker.bingSearchAutocompleter,
                    AutocompleterWorker.wikiSearchAutocompleter,
                    AutocompleterWorker.copyTextAutocompleter,
                    AutocompleterWorker.helpAutocompleter,
                    AutocompleterWorker.geomniAutocompleter,
                    AutocompleterWorker.exitAutocompleter
                };

        TreeMap<String,AutocompleterInterface> prefixed = new TreeMap<String,AutocompleterInterface>();
        
        ArrayList<AutocompleterInterface> noPrefixed = new ArrayList<AutocompleterInterface>();
        
        for (AutocompleterInterface autocompleter : genericAutocompleters)
        {
            String prefix = autocompleter.getPrefix();
            
            if (prefix != null && prefix.length() > 0)
                prefixed.put(prefix, autocompleter);
            else
                noPrefixed.add(autocompleter);
        }
        
        AutocompleterWorker.autocompletersByPrefix = Collections.unmodifiableMap(prefixed); 
        
        AutocompleterWorker.autocompletersWithNoPrefix = Collections.unmodifiableCollection(noPrefixed);
        
        AutocompleterWorker.allAutocompleters = Collections.unmodifiableCollection(Arrays.asList(genericAutocompleters));
    }
    
    final private int n;
    {
        synchronized (AutocompleterWorker.class)
        {
            n = ++ currentN;
        }
    }
    
    class SuggestionList
    {
    	final public ArrayList<Suggestion> arrayList = new ArrayList<Suggestion>();
    	
    	final public DefaultListModel<Suggestion> listModel = new DefaultListModel<Suggestion>();

		public boolean contains(Suggestion suggestion)
		{
			return this.arrayList.contains(suggestion);
		}

		public void addElement(Suggestion suggestion)
		{
			for (Suggestion s : this.arrayList)
				if (s.equals(suggestion))
					throw new AssertionError();
			
			this.arrayList.add(suggestion);
			
			this.listModel.addElement(suggestion);
		}

		public boolean isEmpty()
		{
			return this.arrayList.isEmpty();
		}

		public ListModel<Suggestion> getListModel()
		{
			return this.listModel;
		}
    }
    
    final public SuggestionList listModel = new SuggestionList();

    final public String text;

    final private History history;
    
    final private JFrame parent;

    private Suggestion currentSuggestion;
    
    private Throwable throwable;

    private ArrayList<Suggestion> suggestions = new ArrayList<Suggestion>();
    
    public AutocompleterWorker(String text, History history, JFrame parent)
    {
        this.text = text;
        this.history = history;
        this.parent = parent;
        
        this.currentSuggestion = validate(text, parent);
    }
    
    @Override
    protected Void doInBackground() throws Exception
    {
        try
        {
            if (this.text.isEmpty())
            {
                for (Suggestion suggestion : this.history)
                    publishSuggestions(suggestion);
            }
            else
            {
                for (Suggestion suggestion : this.history)
                {
                    if (this.wasCancelled())
                        break;
                    
                    Suggestion historySuggestion = suggestion.historySuggestion(this.text);
                    
                    if (historySuggestion != null)
                        this.publishSuggestions(historySuggestion);
                }
                
                boolean foundPrefix = false;
                
                for (Map.Entry<String,AutocompleterInterface> entry : autocompletersByPrefix.entrySet())
                {
                    String prefix = entry.getKey();
                    AutocompleterInterface autocompleter = entry.getValue();

                    if (this.wasCancelled())
                        break;
                    
                    if (this.text.startsWith(prefix) && Character.isWhitespace(this.text.charAt(prefix.length())))
                    {
                        foundPrefix = true;
                        
                        String textWithNoPrefix = this.text.substring(prefix.length() + 1);
                        
                        if (textWithNoPrefix.trim().length() > 0)
                            autocompleter.autocomplete(this, textWithNoPrefix, this.parent);
                    }
                }
                
                if (!foundPrefix)
                {
                    for (AutocompleterInterface autocompleter : autocompletersWithNoPrefix)
                    {
                        autocompleter.autocomplete(this, this.text, this.parent);
                    }
                }
            }
            
            return null;
        }
        catch(Throwable t)
        {
            this.throwable = t;
            
            return null;
        }
    }

    @Override
    public void publishSuggestions(Suggestion ... suggestions)
    {
        for (Suggestion suggestion : suggestions)
        {
            if (this.wasCancelled())
                return;
                
            synchronized (AutocompleterWorker.class)
            {
                if (suggestion.equals(this.currentSuggestion))
                    continue;
                    
                if (this.suggestions.contains(suggestion))
                    continue;
            }
            
            synchronized (AutocompleterWorker.class)
            {
                if (this.suggestions.size() == MAX_SUGGESTIONS_COUNT)
                {
                    suggestion = new Suggestion.NoSuggestion(
                            Messages.getString("Autocompleter.TooManySuggestions")
                            .replaceAll("#1", String.valueOf(MAX_SUGGESTIONS_COUNT)), 
                        Resources.InfoIcon);
                }

                this.suggestions.add(suggestion);
                
                this.publish(suggestion);
            }
        }
    }
    
    @Override
    protected void process(List<Suggestion> suggestions)
    {
        if (!this.wasDeprecated())
        {
            for (Suggestion suggestion : suggestions)
            {
                synchronized (AutocompleterWorker.class)
                {
                	if (!this.listModel.contains(suggestion))
                		this.listModel.addElement(suggestion);
                }
            }
        }
    }
    
    public Suggestion validate(String text, JFrame parent)
    {
        boolean foundPrefix = false;
        
        for (Map.Entry<String,AutocompleterInterface> entry : autocompletersByPrefix.entrySet())
        {
            String prefix = entry.getKey();
            AutocompleterInterface autocompleter = entry.getValue();

            if (this.wasCancelled())
                break;
            
            if (this.text.startsWith(prefix + " "))
            {
                foundPrefix = true;
                
                String textWithNoPrefix = this.text.substring(prefix.length() + 1);
                
                if (textWithNoPrefix.trim().length() > 0)
                {
                    Suggestion suggestion = autocompleter.validate(textWithNoPrefix, parent);
                        
                    if (suggestion != null)
                        return suggestion;
                }
            }
        }
        
        
        if (!foundPrefix)
        {
            for (AutocompleterInterface autocompleter : autocompletersWithNoPrefix)
            {
                if (this.wasCancelled())
                    return null;
                    
                Suggestion suggestion = autocompleter.validate(text, parent);
                
                if (suggestion != null)
                    return suggestion;
            }
        }
            
        return null;
    }

    @Override
    public boolean wasCancelled()
    {
        synchronized (AutocompleterWorker.class)
        {
            return this.n != AutocompleterWorker.currentN || this.suggestions.size() > MAX_SUGGESTIONS_COUNT;
        }
    }

    @Override
    public boolean wasDeprecated()
    {
        synchronized (AutocompleterWorker.class)
        {
            return this.n != AutocompleterWorker.currentN;
        }
    }
    public static JMenuItem[] getSystemTrayMenuItems()
    {
        ArrayList<JMenuItem> menuItems = new ArrayList<JMenuItem>();
        
        for (AutocompleterInterface autocompleter : allAutocompleters)
        {
            JMenuItem menuItem = autocompleter.getSystemTrayMenuItem();
            
            if (menuItem != null)
                menuItems.add(menuItem);
        }
        
        return menuItems.toArray(new JMenuItem[0]);
    }

    public Throwable getThrowable()
    {
        return this.throwable;
    }

    @Override
    public boolean isCurrentSuggestion(Suggestion suggestion)
    {
        return suggestion.equals(this.currentSuggestion);
    }

    @Override
    public boolean isAnySuggestion(Class<? extends Suggestion> clazz)
    {
        synchronized (AutocompleterWorker.class)
        {
            if (this.currentSuggestion != null && clazz.isInstance(this.currentSuggestion))
                return true;
            
            for (Suggestion suggestion : this.suggestions)
            {
                if (clazz.isInstance(suggestion))
                    return true;
            }
        }
        
        return false;
    }

    @Override
    public boolean containsAnySuggestion()
    {
        return this.currentSuggestion != null || !this.suggestions.isEmpty();
    }
}
