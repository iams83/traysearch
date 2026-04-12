package traysearch.web;

import java.awt.Desktop;
import java.awt.Font;
import java.awt.Toolkit;
import java.awt.datatransfer.Clipboard;
import java.awt.datatransfer.StringSelection;
import java.awt.event.ActionEvent;
import java.awt.event.ActionListener;
import java.awt.event.InputEvent;
import java.awt.event.KeyEvent;
import java.io.File;
import java.io.IOException;
import java.net.URI;
import java.net.URISyntaxException;
import java.util.regex.Pattern;

import javax.swing.Icon;
import javax.swing.JFrame;
import javax.swing.JMenuItem;
import javax.swing.JOptionPane;
import javax.swing.JPopupMenu;
import javax.swing.KeyStroke;

import org.json.JSONException;
import org.json.JSONObject;

import com.sun.jna.platform.win32.Advapi32Util;
import com.sun.jna.platform.win32.WinReg;

import traysearch.Messages;
import traysearch.SearchDialog;
import traysearch.Suggestion;
import traysearch.SuggestionObserver;
import traysearch.file.FileAutocompleter;
import traysearch.file.FileShortcut;
import traysearch.file.FileShortcutsAutocompleter;
import traysearch.file.FileSuggestion;
import traysearch.rsrc.Resources;

@SuppressWarnings("unused")
public class WebSuggestion extends Suggestion
{
    public static Icon getDefaultBrowserIcon()
    {
        String value = Advapi32Util.registryGetStringValue(WinReg.HKEY_CLASSES_ROOT, "http\\shell\\open\\command", null);

        if (value == null)
        {
            return null;
        }
        else if (value.startsWith("\""))
        {
            int indexOfEnding = value.indexOf('"', 1);
            
            return FileSuggestion.fileSystemView.getSystemIcon(
                    FileAutocompleter.getFileFromText(value.substring(1, indexOfEnding)));
        }
        else if (value.contains(" "))
        {
            int indexOfEnding = value.indexOf(' ', 1);
            
            return FileSuggestion.fileSystemView.getSystemIcon(
                    FileAutocompleter.getFileFromText(value.substring(0, indexOfEnding)));
        }
        else
        {
            return null;
        }
    }
    
    final public static Icon DEFAULT_BROWSER_ICON = getDefaultBrowserIcon();

    final private String hint;
    final URI url;

    public WebSuggestion(String displayString, URI url)
    {
        super(displayString, DEFAULT_BROWSER_ICON);
        
        this.hint = null;
        this.url = url;
    }

    public WebSuggestion(String displayString, String hint, URI url)
    {
        super(displayString, DEFAULT_BROWSER_ICON);
        
        this.hint = hint;
        this.url = url;
    }
    
    public WebSuggestion(String displayString, URI url, Icon icon)
    {
        super(displayString, icon);
        
        this.hint = null;
        this.url = url;
    }

    public WebSuggestion(String displayString, String hint, URI url, Icon icon)
    {
        super(displayString, icon);
        
        this.hint = hint;
        this.url = url;
    }

    public WebSuggestion(JSONObject o)
    {
        super(o);
        
        this.hint = o.optString("hint");

        try
        {
            this.url = new URI(o.getString("url"));
        }
        catch(URISyntaxException e)
        {
            throw new JSONException(e);
        }
    }
    
    @Override
    public JSONObject toJSON()
    {
        JSONObject o = super.toJSON();
        
        if (this.hint != null)
            o.put("hint", this.hint);
        
        o.put("url", url.toString());
        
        return o;
    }
    
    @Override
    public void run(Modifier modifier, SuggestionObserver searchDialog)
    {
        if (modifier == Modifier.CONTROL)
        {
            WebSuggestion dotCom = WebSuggestion.dotComIze(this.displayString, this.url.toString(), ".com");
            
            if (dotCom != null)
            {
                dotCom.browseSearch(searchDialog.getFrame());
                
                return;
            }
        }

        else if (modifier == Modifier.SHIFT)
        {
            WebSuggestion dotEs = WebSuggestion.dotComIze(this.displayString, this.url.toString(), ".es");
            
            if (dotEs != null)
            {
                dotEs.browseSearch(searchDialog.getFrame());
                
                return;
            }
        }
        
        this.browseSearch(searchDialog.getFrame());
    }
    
    private void browseSearch(JFrame parent)
    {
        try
        {
            Desktop.getDesktop().browse(this.url);
        }
        catch (IOException e)
        {
            SearchDialog.showMessageDialog(parent, e);
        }
    }

    @Override
    public void fillSuggestionPopup(JPopupMenu popup, SuggestionObserver searchDialog)
    {
        JMenuItem browseURL = new JMenuItem(Messages.getString("GoogleAutocompleter.Browse").replace("#1", this.displayString), Resources.BrowseIcon);
        
        browseURL.setFont(browseURL.getFont().deriveFont(Font.BOLD));
        browseURL.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                WebSuggestion.this.browseSearch(searchDialog.getFrame());
            }
        });
        
        popup.add(browseURL);
        
        for (String domainSuffix : domainSuffixesForAutocompletion)
        {
            WebSuggestion dotCom = WebSuggestion.dotComIze(this.displayString, this.url.toString(), domainSuffix);
            
            if (dotCom != null)
            {
                JMenuItem browseDotComURL = new JMenuItem(Messages.getString("GoogleAutocompleter.Browse").replace("#1", dotCom.displayString), Resources.BrowseIcon);
                
                browseDotComURL.setFont(browseDotComURL.getFont().deriveFont(Font.BOLD));
                browseDotComURL.addActionListener(new ActionListener()
                {
                    @Override
                    public void actionPerformed(ActionEvent e)
                    {
                        dotCom.browseSearch(searchDialog.getFrame());
                    }
                });
                
                popup.add(browseDotComURL);
            }
        }
        
        JMenuItem copyPathToClipboard = new JMenuItem(
                Messages.getString("FileAutocompleter.CopyPathToCliboard").replace("#1", this.displayString), 
                Resources.ClipboardIcon);
        
        copyPathToClipboard.setFont(copyPathToClipboard.getFont().deriveFont(Font.PLAIN));
        copyPathToClipboard.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                WebSuggestion.this.copyPathToClipboard();
            }
        });
        
        popup.add(copyPathToClipboard);

        popup.addSeparator();
        
        if (!(this instanceof WebShortcut))
        {
            JMenuItem addShortcutAs = new JMenuItem(
                    Messages.getString("FileAutocompleter.AddShortcutAs"), 
                    Resources.FileDetailsIcon);
            
            addShortcutAs.setFont(addShortcutAs.getFont().deriveFont(Font.PLAIN));
            addShortcutAs.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    String alias = JOptionPane.showInputDialog(searchDialog.getFrame(), 
                            Messages.getString("FileAutocompleter.AddShortcutAs"), 
                            "");
                    
                    if (alias != null && !alias.trim().isEmpty())
                    {
                        WebShortcutsAutocompleter.addSuggestion(
                                WebSuggestion.this, alias.split(","));
                    
                        if (searchDialog != null)
                            searchDialog.autocomplete();
                    }
                }
            });
            
            popup.add(addShortcutAs);
        }
    }

    protected void copyPathToClipboard()
    {
        StringSelection stringSelection = new StringSelection(this.url.toString());
        Clipboard clpbrd = Toolkit.getDefaultToolkit().getSystemClipboard();
        clpbrd.setContents(stringSelection, null);
    }

    @Override
    public String getHintText()
    {
        return this.hint;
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
    
    @Override
    public boolean equals(Object o)
    {
        if (o instanceof WebSuggestion)
        {
            WebSuggestion s = (WebSuggestion) o;
            
            return this.url.equals(s.url);
        }
        
        return false;
    }

    static final Pattern domainPattern = Pattern.compile("[\\w\\d]+(\\.[\\w\\d]+)+\\.?");

    static final String[] allDomainSuffixes = new String[] { ".com", ".org", ".net", ".int", ".edu", ".gov", ".mil", ".es" };
    
    static final String[] domainSuffixesForAutocompletion = new String[] { ".com", ".org", ".net" };
    
    static public WebSuggestion dotComIze(String displayString, String urlAsString, String domainSuffix)
    {
        String domain = urlAsString;
        
        if (domain.startsWith("http://"))
            domain = domain.substring(7);
        
        else if (domain.startsWith("https://"))
            domain = domain.substring(8);
        
        if (domain.equals("www.") || !domainPattern.matcher(domain).matches())
            return null;

        if (domain.endsWith("."))
        {
            String displayStringDotCom = domain + domainSuffix.substring(1);
            
            try
            {
                URI urlDotCom = new URI(urlAsString + domainSuffix.substring(1));
                
                WebSuggestion suggestionDotCom = new WebSuggestion(displayStringDotCom, urlDotCom.toString(), urlDotCom);
                
                return suggestionDotCom;
            }
            catch(URISyntaxException e)
            {
                return null;
            }
        }

        for (String otherDomainSuffix : allDomainSuffixes)
        {
            if (!otherDomainSuffix.equals(domainSuffix))
            {
                if (displayString.toLowerCase().endsWith(otherDomainSuffix))
                    return null;
            }
        }

        for (int i = domainSuffix.length(); i >= 0; i --)
        {
            if (displayString.lastIndexOf(".") == displayString.length() - 2 && i < 2)
                continue;
            
            if (displayString.lastIndexOf(".") == displayString.length() - 3 && i < 3)
                continue;

            String domainSuffixSuffix = domainSuffix.substring(i, domainSuffix.length()); 
            
            String displayStringDotCom = displayString + domainSuffixSuffix;
            
            if (displayStringDotCom.toLowerCase().endsWith(domainSuffix))
            {
                try
                {
                    URI urlDotCom = new URI(urlAsString + domainSuffixSuffix);
                    
                    WebSuggestion suggestionDotCom = new WebSuggestion(displayStringDotCom, urlDotCom.toString(), urlDotCom);
                    
                    return suggestionDotCom;
                }
                catch(URISyntaxException e)
                {
                    return null;
                }
            }
        }

        return null;
    }
}