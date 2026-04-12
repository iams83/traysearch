package traysearch.calc;

import java.awt.Font;
import java.awt.Toolkit;
import java.awt.datatransfer.Clipboard;
import java.awt.datatransfer.StringSelection;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.util.TreeMap;

import javax.swing.JFrame;
import javax.swing.JMenuItem;
import javax.swing.JPopupMenu;

import org.json.JSONObject;

import traysearch.Autocompleter;
import traysearch.AutocompleterInterface;
import traysearch.Messages;
import traysearch.Suggestion;
import traysearch.SuggestionObserver;
import traysearch.rsrc.Resources;

public class CalculatorAutocompleter implements AutocompleterInterface
{
    static public class CalculatorSuggestion extends Suggestion
    {
        final public String computation;
        
        public CalculatorSuggestion(String computation, String value)
        {
            super(value, Resources.CalculatorIcon);
            
            this.computation = computation;
        }

        public CalculatorSuggestion(JSONObject o)
        {
            super(o);
            
            this.computation = o.getString("computation");
        }
        
        @Override
        public JSONObject toJSON()
        {
            JSONObject o = super.toJSON();
            
            o.put("computation", this.computation);
            
            return o;
        }
        
        @Override
        public boolean equals(Object o)
        {
            if (o instanceof CalculatorSuggestion)
            {
                CalculatorSuggestion s = (CalculatorSuggestion) o; 
                
                return s.computation.equals(this.computation);
            }
            
            return false;
        }
        
        @Override
        public void run(Modifier modifier, SuggestionObserver parent)
        { 
            this.copyResultToClipboard();
        }

        public void copyResultToClipboard()
        {
            StringSelection stringSelection = new StringSelection(this.displayString);
            Clipboard clpbrd = Toolkit.getDefaultToolkit().getSystemClipboard();
            clpbrd.setContents(stringSelection, null);
        }

        @Override
        public void fillSuggestionPopup(JPopupMenu popup, SuggestionObserver searchDialog)
        {
            JMenuItem copyToClipboard = new JMenuItem(Messages.getString("CalculatorAutocompleter.CopyResultToCliboard").replace("#1", this.displayString), this.icon);
            
            copyToClipboard.setFont(copyToClipboard.getFont().deriveFont(Font.BOLD));
            copyToClipboard.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    CalculatorSuggestion.this.copyResultToClipboard();
                }
            });
            
            popup.add(copyToClipboard);
        }

        @Override
        public String getHintText()
        {
            return "= " + this.computation;
        }

        @Override
        public Suggestion expand(String displayString)
        {
            return null;
        }

        @Override
        public boolean canBeUsedForTabs()
        {
            return false;
        }
    }
    
    TreeMap<String,CalculatorSuggestion> cachedSuggestions = new TreeMap<String,CalculatorSuggestion>();

    @Override
    public String getPrefix()
    {
        return null;
    }

    private CalculatorSuggestion performCalculation(String text)
    {
        try
        {
            text = text.trim();
            
            String result = CalcParser.calculate(text);
            
            if (result != null && !result.isEmpty())
            {
                if (result.endsWith(".0"))
                    result = result.substring(0, result.length() - 2);
                
                return new CalculatorSuggestion(text, result);
            }            
            
            return null;
        }
        catch(NumberFormatException | ParseException e)
        {
            return null;
        }
    }
    
    @Override
    public void autocomplete(Autocompleter autocompleter, String text, JFrame parent)
    {
        text = text.trim();
        
        CalculatorSuggestion cachedSuggestion = this.cachedSuggestions.get(text);
        
        if (cachedSuggestion != null)
        {
            autocompleter.publishSuggestions(cachedSuggestion);
            
            return;
        }
        
        CalculatorSuggestion newSuggestion = performCalculation(text);
        
        if (newSuggestion != null)
        {
            this.cachedSuggestions.put(text, newSuggestion);
            
            autocompleter.publishSuggestions(newSuggestion);
        }
    }

    @Override
    public Suggestion validate(String text, JFrame parent)
    {
        try
        {
            Double.parseDouble(text);
            
            return new CalculatorSuggestion(text, text);
        }
        catch(NumberFormatException e)
        {
            return null;
        }
    }

    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        return null;
    }
}
