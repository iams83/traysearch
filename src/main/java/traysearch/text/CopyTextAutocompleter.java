package traysearch.text;

import java.awt.Font;
import java.awt.Toolkit;
import java.awt.datatransfer.Clipboard;
import java.awt.datatransfer.StringSelection;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;

import javax.swing.JFrame;
import javax.swing.JMenuItem;
import javax.swing.JPopupMenu;

import org.json.JSONObject;

import traysearch.Autocompleter;
import traysearch.AutocompleterInterface;
import traysearch.Messages;
import traysearch.Suggestion;
import traysearch.SuggestionObserver;
import traysearch.file.FileAutocompleter;
import traysearch.rsrc.Resources;

public class CopyTextAutocompleter implements AutocompleterInterface
{
    static public class TextSuggestion extends Suggestion
    {
        final public CopyTextAlgorithm copyTextAlgorithm;
        final public String originalText;
        
        public TextSuggestion(CopyTextAlgorithm copyTextAlgorithm, String originalText)
        {
            super(copyTextAlgorithm.algorithm.transformText(originalText), Resources.TextIcon);
            
            this.copyTextAlgorithm = copyTextAlgorithm;
            this.originalText = originalText;
        }

        public TextSuggestion(JSONObject o)
        {
            super(o);
            
            this.copyTextAlgorithm = CopyTextAlgorithm.valueOf(o.getString("copyTextAlgorithm"));
            this.originalText = o.getString("originalText");
        }
        
        @Override
        public JSONObject toJSON()
        {
            JSONObject o = super.toJSON();
            
            o.put("copyTextAlgorithm", this.copyTextAlgorithm.toString());
            o.put("originalText", this.originalText);
            
            return o;
        }
        
        @Override
        public boolean equals(Object o)
        {
            if (o instanceof TextSuggestion)
            {
                TextSuggestion s = (TextSuggestion) o; 
                
                return s.displayString.equals(this.displayString);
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
            JMenuItem copyToClipboard = new JMenuItem(Messages.getString("TextAutocompleter.CopyResultToCliboard").replace("#1", this.displayString), this.icon);
            
            copyToClipboard.setFont(copyToClipboard.getFont().deriveFont(Font.BOLD));
            copyToClipboard.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    TextSuggestion.this.copyResultToClipboard();
                }
            });
            
            popup.add(copyToClipboard);
        }

        @Override
        public String getHintText()
        {
            return "= " + Messages.getString("TextAutocompleter." + this.copyTextAlgorithm.name());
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
    
    @Override
    public String getPrefix()
    {
        return null;
    }

    @Override
    public void autocomplete(Autocompleter autocompleter, String text, JFrame parent)
    {
        text = text.trim();

        if (text.length() < 4 ||
            CopyTextAlgorithm.countWords(text) < 2 ||
            autocompleter.containsAnySuggestion())
        {
            return;
        }
        
        boolean anyAlphabetic = false;
        
        for (char c : text.toCharArray())
        {
            if (Character.isAlphabetic(c))
                anyAlphabetic = true;
        }

        if (!anyAlphabetic)
            return;

        if (FileAutocompleter.isPathStart(text))
            return;
        
        for (CopyTextAlgorithm value : CopyTextAlgorithm.values())
        {
            TextSuggestion newSuggestion = new TextSuggestion(value, text);
            
            if (newSuggestion.displayString != null && !text.equals(newSuggestion.displayString))
                autocompleter.publishSuggestions(newSuggestion);
        }
    }

    @Override
    public Suggestion validate(String text, JFrame parent)
    {
        return null;
    }

    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        return null;
    }
}
