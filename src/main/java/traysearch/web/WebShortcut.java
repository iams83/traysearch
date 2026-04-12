package traysearch.web;

import java.awt.Font;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.net.URI;
import java.util.ArrayList;

import javax.swing.JMenuItem;
import javax.swing.JOptionPane;
import javax.swing.JPopupMenu;

import org.json.JSONObject;

import traysearch.Messages;
import traysearch.Suggestion;
import traysearch.SuggestionObserver;
import traysearch.rsrc.Resources;

public class WebShortcut extends WebSuggestion
{
    final private ArrayList<String> alias = new ArrayList<String>();
    
    public WebShortcut(String displayValue, String hint, URI url)
    {
        super(displayValue, hint, url);
    }

    public WebShortcut(JSONObject o)
    {
        super(o);
    }
    
    @Override
    public JSONObject toJSON()
    {
        return super.toJSON();
    }
    
    @Override
    public Suggestion expand(String displayString)
    {
        return new WebSuggestion(this.url.toString(), this.url, this.icon);
    }
    
    public void clearAlias()
    {
        this.alias.clear();
    }

    public void addAlias(String ... alias)
    {
        for (String a : alias)
        {
            String trimmedAlias = a.trim();
            
            if (!trimmedAlias.isEmpty() && !this.alias.contains(trimmedAlias))
                this.alias.add(trimmedAlias);
        }
    }
    
    public String[] listAlias()
    {
        return this.alias.toArray(new String[0]);
    }


    @Override
    public void fillSuggestionPopup(JPopupMenu popup, SuggestionObserver searchDialog)
    {
        super.fillSuggestionPopup(popup, searchDialog);
        
        this.fillShortcutSuggestionPopup(popup, searchDialog);
    }

    public void fillShortcutSuggestionPopup(JPopupMenu popup, SuggestionObserver searchDialog)
    {
        JMenuItem removeShortcut = new JMenuItem(
                Messages.getString("FileAutocompleter.RemoveShortcut").replace("#1", this.displayString), 
                Resources.ShortcutIconPressed);
        
        removeShortcut.setFont(removeShortcut.getFont().deriveFont(Font.PLAIN));
        removeShortcut.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                WebShortcutsAutocompleter.removeSuggestion(WebShortcut.this);
                
                if (searchDialog != null)
                    searchDialog.autocomplete();
            }
        });
        
        popup.add(removeShortcut);
        
        JMenuItem updateShortcutAlias = new JMenuItem(
                Messages.getString("FileAutocompleter.UpdateShortcutAlias"), 
                Resources.ShortcutIconPressed);
        
        updateShortcutAlias.setFont(updateShortcutAlias.getFont().deriveFont(Font.PLAIN));
        updateShortcutAlias.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                String alias = JOptionPane.showInputDialog(searchDialog.getFrame(), 
                        Messages.getString("FileAutocompleter.UpdateShortcutAlias"), 
                        String.join(", ", WebShortcut.this.listAlias()));
                
                if (alias != null && !alias.trim().isEmpty())
                {
                    WebShortcutsAutocompleter.removeSuggestion(WebShortcut.this);

                    WebShortcutsAutocompleter.addSuggestion(WebShortcut.this, alias.split(","));
                
                    if (searchDialog != null)
                        searchDialog.autocomplete();
                }
            }
        });
        
        popup.add(updateShortcutAlias);
    }
}
