package traysearch.file;

import java.awt.Font;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.io.File;
import java.util.ArrayList;

import javax.swing.JMenuItem;
import javax.swing.JOptionPane;
import javax.swing.JPopupMenu;

import org.json.JSONObject;

import traysearch.Messages;
import traysearch.SuggestionObserver;
import traysearch.rsrc.Resources;

public class FileShortcut extends FileSuggestion
{
    final private ArrayList<String> alias = new ArrayList<String>();
    
    public FileShortcut(String displayString, File file, boolean canBeSavedInHistory)
    {
        super(displayString, file, canBeSavedInHistory);
    }

    public FileShortcut(JSONObject o)
    {
        super(o);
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
                FileShortcutsAutocompleter.removeSuggestion(FileShortcut.this);
                
                if (searchDialog != null)
                    searchDialog.autocomplete();
            }
        });
        
        popup.add(removeShortcut);
        
        JMenuItem updateShortcutAlias = new JMenuItem(
                Messages.getString("FileAutocompleter.UpdateShortcutAlias").replace("#1", this.getDefaultAliasName()), 
                Resources.ShortcutIconPressed);
        
        updateShortcutAlias.setFont(updateShortcutAlias.getFont().deriveFont(Font.PLAIN));
        updateShortcutAlias.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                String alias = JOptionPane.showInputDialog(searchDialog.getFrame(), 
                        Messages.getString("FileAutocompleter.UpdateShortcutAlias"), 
                        String.join(", ", FileShortcut.this.listAlias()));
                
                if (alias != null && !alias.trim().isEmpty())
                {
                    FileShortcutsAutocompleter.removeSuggestion(FileShortcut.this);

                    FileShortcutsAutocompleter.addSuggestion(FileShortcut.this, alias.split(","));
                
                    if (searchDialog != null)
                        searchDialog.autocomplete();
                }
            }
        });
        
        popup.add(updateShortcutAlias);
    }
}
