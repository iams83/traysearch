package traysearch.text;

import java.awt.Font;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.io.IOException;

import javax.swing.JFrame;
import javax.swing.JMenuItem;
import javax.swing.JPopupMenu;

import org.json.JSONObject;

import traysearch.Autocompleter;
import traysearch.AutocompleterInterface;
import traysearch.HelpWindow;
import traysearch.Messages;
import traysearch.Suggestion;
import traysearch.SuggestionObserver;
import traysearch.TraySearch;
import traysearch.rsrc.Resources;

public class HelpAutocompleter implements AutocompleterInterface
{
    static public class HelpSuggestion extends Suggestion
    {
        public HelpSuggestion()
        {
            super("?", Resources.HelpIcon);
        }

        public HelpSuggestion(JSONObject o)
        {
            super(o);
        }
        
        @Override
        public JSONObject toJSON()
        {
            return super.toJSON();
        }
        
        @Override
        public boolean equals(Object o)
        {
            return (o instanceof HelpSuggestion);
        }
        
        @Override
        public void run(Modifier modifier, SuggestionObserver parent)
        { 
            try
            {
                HelpWindow helpWindow = new HelpWindow(TraySearch.class.getResourceAsStream("/traysearch/doc/index.html"));
    
                helpWindow.setTitle(Messages.getString("TraySearch.Reference.Title")); //$NON-NLS-1$
                helpWindow.setIconImage(Resources.AppIcon.getImage());
                helpWindow.setSize(850, 400);
                helpWindow.setVisible(true);
            }
            catch(IOException e)
            {
                // This code should never be reached.
            }
        }

        @Override
        public void fillSuggestionPopup(JPopupMenu popup, SuggestionObserver searchDialog)
        {
            JMenuItem openReference = new JMenuItem(Messages.getString("TraySearch.Reference"));
            
            openReference.setIcon(Resources.HelpIcon);
            openReference.setFont(openReference.getFont().deriveFont(Font.BOLD));
            openReference.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    HelpSuggestion.this.run(Modifier.NONE, searchDialog);
                }
            });
            
            popup.add(openReference);
        }

        @Override
        public String getHintText()
        {
            return "= " + Messages.getString("TraySearch.Reference.Title");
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
        if (text.trim().equals("?"))
        {
            HelpSuggestion newSuggestion = new HelpSuggestion();
        
            autocompleter.publishSuggestions(newSuggestion);
        }
    }

    @Override
    public Suggestion validate(String text, JFrame parent)
    {
        if (text.trim().equals("?"))
        {
            HelpSuggestion newSuggestion = new HelpSuggestion();
        
            return newSuggestion;
        }
        
        return null;
    }

    @Override
    public JMenuItem getSystemTrayMenuItem()
    {
        return null;
    }
}
