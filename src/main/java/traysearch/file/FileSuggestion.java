package traysearch.file;

import java.awt.Color;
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

import javax.swing.Icon;
import javax.swing.JFrame;
import javax.swing.JMenuItem;
import javax.swing.JOptionPane;
import javax.swing.JPopupMenu;
import javax.swing.KeyStroke;
import javax.swing.SwingUtilities;
import javax.swing.filechooser.FileSystemView;

import org.json.JSONObject;

import com.sun.jna.platform.win32.Shell32;
import com.sun.jna.platform.win32.ShellAPI.SHELLEXECUTEINFO;

import traysearch.Messages;
import traysearch.SearchDialog;
import traysearch.Suggestion;
import traysearch.SuggestionObserver;
import traysearch.rsrc.Resources;

public class FileSuggestion extends Suggestion
{
    public static File editApplication;
    
    public static String[] mediaFileExtensions;
    
    public static File mediaPlayerApplication;
    
    public static Icon editIcon = Resources.EditIcon;
    
    public static Icon mediaIcon = Resources.MediaIcon;
    
    final public static FileSystemView fileSystemView = FileSystemView.getFileSystemView();

    final public File file;

    final private boolean canBeSavedInHistory;
    
    public FileSuggestion(String displayString, File file, boolean canBeSavedInHistory)
    {
        super(displayString, file.exists() ? fileSystemView.getSystemIcon(file) : Resources.NotFoundIcon);
        
        if (!file.exists())
            this.color = Color.red.darker();
        
        this.file = file;
        
        this.canBeSavedInHistory = canBeSavedInHistory; 
    }
    
    public FileSuggestion(JSONObject o)
    {
        super(o);
        
        this.canBeSavedInHistory = o.optBoolean("canBeSavedInHistory");
        
        this.file = new File(o.getString("file"));
    }

    @Override
    public boolean canBeSavedInHistory()
    {
        return this.canBeSavedInHistory;
    }

    @Override
    public JSONObject toJSON()
    {
        JSONObject o = super.toJSON();
        
        o.put("file", this.file.toString());
        o.put("canBeSavedInHistory", this.canBeSavedInHistory);
        
        return o;
    }
    
    @Override
    public void run(Modifier modifier, SuggestionObserver searchDialog)
    {
    	if (modifier == Modifier.SHIFT_ALT)
        {
            if (isGitBashAvailable())
                openGitBashHere(searchDialog.getFrame());
        }
        else if (modifier == Modifier.SHIFT_CONTROL)
        {
            if (isMediaFile(this.file) || this.containsMediaFiles())
                playMediaFile(searchDialog.getFrame());
        }
        else if (modifier == Modifier.CONTROL)
        {
            openFileFolder(searchDialog.getFrame());
        }
        else if (modifier == Modifier.SHIFT)
        {
            if (this.file.isDirectory())
                openCMDHere(searchDialog.getFrame());
            else
                editFile(searchDialog.getFrame());
        }
        else if (modifier == Modifier.ALT)
        {
            displayFileDetails(searchDialog.getFrame());
        }
        else
        {
            openFile(searchDialog.getFrame());
        }
    }

    private void editFile(JFrame parent)
    {
        try
        {
            if (FileSuggestion.editApplication != null)
            {
                System.out.println("\"" + FileSuggestion.editApplication.toString() + "\" \"" + this.file.toString() + "\"");
                
                new ProcessBuilder(FileSuggestion.editApplication.toString(), this.file.toString()).start();
            }
            else
            {
                System.out.println("EDIT " + this.file); //$NON-NLS-1$
                
                Desktop.getDesktop().edit(this.file);
            }
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(parent, e);
        }
    }

    private void openFile(JFrame parent)
    {
        try
        {
            System.out.println("OPEN " + this.file); //$NON-NLS-1$
            
            new ProcessBuilder("explorer.exe", this.file.toString()).start();
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(parent, e);
        }
    }

    private void displayFileDetails(JFrame parent)
    {
        SwingUtilities.invokeLater(new Runnable()
        {
            @Override
            public void run()
            {
                try
                {
                    SHELLEXECUTEINFO info = new SHELLEXECUTEINFO();
                    
                    info.lpFile = FileSuggestion.this.file.getCanonicalPath();
                    info.nShow = 5 /* SW_SHOW */;
                    info.fMask = 0x0000000C /* SEE_MASK_INVOKEIDLIST */;
                    info.lpVerb = "properties";

                    Shell32.INSTANCE.ShellExecuteEx(info);
                }
                catch(Throwable e)
                {
                    SearchDialog.showMessageDialog(parent, e);
                }
            }
        });
    }

    private void openFileFolder(JFrame parent)
    {
        try
        {
            System.out.println("EXPLORE \"" + this.file + "\""); //$NON-NLS-1$ //$NON-NLS-2$
            
            new ProcessBuilder("explorer.exe", "/select," + this.file.toString()).start();
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(parent, e);
        }
    }

    private void openCMDHere(JFrame parent)
    {
        try
        {
            System.out.println("CMD \"" + this.file + "\""); //$NON-NLS-1$ //$NON-NLS-2$
            
            new ProcessBuilder("cmd.exe", "/k", "start", "cmd", "/k", "cd", this.file.toString()).start();
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(parent, e);
        }
    }

    static private boolean isGitBashAvailableVerified = false;
    static private boolean isGitBashAvailable;
    
    static private boolean isGitBashAvailable()
    {
        if (!isGitBashAvailableVerified)
            isGitBashAvailable = new File("C:\\Program Files\\Git\\git-bash.exe").exists();
        
        return isGitBashAvailable;
    }
    
    private static File replacePrefix(File file, String oldPrefix, String newPrefix)
    {
        String fileAsString = file.toString();
        
        if (fileAsString.equalsIgnoreCase(oldPrefix))
            return new File(newPrefix);

        if (fileAsString.length() > (oldPrefix + "\\").length() &&
            fileAsString.substring(0, (oldPrefix + "\\").length()).equalsIgnoreCase((oldPrefix + "\\")))
            return new File(newPrefix + fileAsString.substring(oldPrefix.length()));
        
        if (fileAsString.length() > (oldPrefix + "/").length() &&
            fileAsString.substring(0, (oldPrefix + "/").length()).equalsIgnoreCase((oldPrefix + "/")))
            return new File(newPrefix + fileAsString.substring(oldPrefix.length()));
            
        return file;
    }

    private void openGitBashHere(JFrame parent)
    {
        try
        {
            File file = replacePrefix(this.file, "C:\\Program Files", "C:\\Archivos de Programa");
            
            System.out.println("GITBASH " + file); //$NON-NLS-1$ //$NON-NLS-2$
            
            new ProcessBuilder("C:\\Program Files\\Git\\git-bash.exe", "--cd=" + file.toString()).start();
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(parent, e);
        }
    }

    private void playMediaFile(JFrame parent)
    {
        try
        {
            File file = replacePrefix(this.file, "C:\\Program Files", "C:\\Archivos de Programa");
            
            System.out.println("MEDIA " + file); //$NON-NLS-1$ //$NON-NLS-2$
            
            new ProcessBuilder(FileSuggestion.mediaPlayerApplication.toString(), file.toString()).start();
        }
        catch(IOException e)
        {
            SearchDialog.showMessageDialog(parent, e);
        }
    }

    private void copyPathToClipboard()
    {
        StringSelection stringSelection = new StringSelection(this.file.toString());
        Clipboard clpbrd = Toolkit.getDefaultToolkit().getSystemClipboard();
        clpbrd.setContents(stringSelection, null);
    }

    private void copyPathToClipboardAsCString()
    {
        String string = "\"" + this.file.toString().replaceAll("\\\\", "\\\\\\\\") + "\"";
        
        StringSelection stringSelection = new StringSelection(string);
        Clipboard clpbrd = Toolkit.getDefaultToolkit().getSystemClipboard();
        clpbrd.setContents(stringSelection, null);
    }

    @Override
    public boolean equals(Object o)
    {
        if (o instanceof FileSuggestion)
        {
            FileSuggestion s = (FileSuggestion) o;
            
            try
            {

                if (this.displayString.replaceAll("/$", "").endsWith("porra") && s.displayString.replaceAll("/$", "").endsWith("porra"))
               	{
                	System.out.println((FileAutocompleter.simplifyKeyName(s.file.getCanonicalPath()).equals(
                			FileAutocompleter.simplifyKeyName(this.file.getCanonicalPath())) &&
                		FileAutocompleter.simplifyKeyName(s.displayString).equals(
                				FileAutocompleter.simplifyKeyName(this.displayString))) + ":" + s.displayString + ":" + this.displayString);
               	}
                
                
                return FileAutocompleter.simplifyKeyName(s.file.getCanonicalPath()).equals(
                			FileAutocompleter.simplifyKeyName(this.file.getCanonicalPath())) &&
                		FileAutocompleter.simplifyKeyName(s.displayString).equals(
                				FileAutocompleter.simplifyKeyName(this.displayString));
            }
            catch (IOException e)
            {
                return s.file.equals(this.file) &&
                        s.displayString.replaceAll("/$", "").equals(this.displayString.replaceAll("/$", ""));
            }
        }
        
        return false;
    }

    @Override
    public void fillSuggestionPopup(JPopupMenu popup, SuggestionObserver searchDialog)
    {
        JMenuItem openFile = new JMenuItem(
                Messages.getString("FileAutocompleter.OpenFile").replace("#1", this.displayString), 
                this.icon);
        
        openFile.setFont(openFile.getFont().deriveFont(Font.BOLD));
        openFile.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                FileSuggestion.this.openFile(searchDialog.getFrame());
                
                if (searchDialog != null)
                    searchDialog.acceptCommand(FileSuggestion.this);
            }
        });
        openFile.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_ENTER, 0));
        
        popup.add(openFile);

        if (!this.file.isDirectory())
        {
            JMenuItem editFile = new JMenuItem(
                    Messages.getString("FileAutocompleter.EditFile").replace("#1", this.displayString), 
                    FileSuggestion.editIcon);
            
            editFile.setFont(editFile.getFont().deriveFont(Font.PLAIN));
            editFile.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    FileSuggestion.this.editFile(searchDialog.getFrame());
                    
                    if (searchDialog != null)
                        searchDialog.acceptCommand(FileSuggestion.this);
                }
            });
            editFile.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_ENTER, InputEvent.SHIFT_DOWN_MASK));
        
            popup.add(editFile);

            if (isMediaFile(this.file))
            {
                JMenuItem playMediaFolder = new JMenuItem(
                        Messages.getString("FileAutocompleter.PlayMediaFile").replace("#1", this.displayString), 
                        FileSuggestion.mediaIcon);
                
                playMediaFolder.setFont(openFile.getFont().deriveFont(Font.PLAIN));
                playMediaFolder.addActionListener(new ActionListener()
                {
                    @Override
                    public void actionPerformed(ActionEvent e)
                    {
                        FileSuggestion.this.playMediaFile(searchDialog.getFrame());
                        
                        if (searchDialog != null)
                            searchDialog.acceptCommand(FileSuggestion.this);
                    }
                });
                
                playMediaFolder.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_ENTER, InputEvent.SHIFT_DOWN_MASK | InputEvent.CTRL_DOWN_MASK));
                
                popup.add(playMediaFolder);
            }
        }
        else
        {
            JMenuItem openCMDHere = new JMenuItem(
                    Messages.getString("FileAutocompleter.OpenCMDHere").replace("#1", this.displayString), 
                    Resources.CMDIcon);
            
            openCMDHere.setFont(openFile.getFont().deriveFont(Font.PLAIN));
            openCMDHere.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    FileSuggestion.this.openCMDHere(searchDialog.getFrame());
                    
                    if (searchDialog != null)
                        searchDialog.acceptCommand(FileSuggestion.this);
                }
            });
            openCMDHere.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_ENTER, InputEvent.SHIFT_DOWN_MASK));
            
            popup.add(openCMDHere);

            if (isGitBashAvailable())
            {
                JMenuItem openGitBashHere = new JMenuItem(
                        Messages.getString("FileAutocompleter.OpenGitBashHere").replace("#1", this.displayString), 
                        Resources.GitBashIcon);
                
                openGitBashHere.setFont(openFile.getFont().deriveFont(Font.PLAIN));
                openGitBashHere.addActionListener(new ActionListener()
                {
                    @Override
                    public void actionPerformed(ActionEvent e)
                    {
                        FileSuggestion.this.openGitBashHere(searchDialog.getFrame());
                        
                        if (searchDialog != null)
                            searchDialog.acceptCommand(FileSuggestion.this);
                    }
                });
                openGitBashHere.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_ENTER, InputEvent.SHIFT_DOWN_MASK | InputEvent.ALT_DOWN_MASK));
                
                popup.add(openGitBashHere);
            }
            
            if (FileSuggestion.mediaPlayerApplication != null && containsMediaFiles())
            {
                JMenuItem playMediaFolder = new JMenuItem(
                        Messages.getString("FileAutocompleter.PlayMediaFolder").replace("#1", this.displayString), 
                        FileSuggestion.mediaIcon);
                
                playMediaFolder.setFont(openFile.getFont().deriveFont(Font.PLAIN));
                playMediaFolder.addActionListener(new ActionListener()
                {
                    @Override
                    public void actionPerformed(ActionEvent e)
                    {
                        FileSuggestion.this.playMediaFile(searchDialog.getFrame());
                        
                        if (searchDialog != null)
                            searchDialog.acceptCommand(FileSuggestion.this);
                    }
                });
                
                playMediaFolder.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_ENTER, InputEvent.SHIFT_DOWN_MASK | InputEvent.CTRL_DOWN_MASK));
                
                popup.add(playMediaFolder);
            }
        }
        

        File parentFile = this.file.getParentFile();
        
        if (parentFile != null)
        {
            JMenuItem openFileFolder = new JMenuItem(
                    Messages.getString("FileAutocompleter.OpenFileLocation").replace("#1", parentFile.toString()), 
                    fileSystemView.getSystemIcon(parentFile));

            openFileFolder.setFont(openFile.getFont().deriveFont(Font.PLAIN));
            openFileFolder.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    FileSuggestion.this.openFileFolder(searchDialog.getFrame());
                    
                    if (searchDialog != null)
                        searchDialog.acceptCommand(FileSuggestion.this);
                }
            });
            openFileFolder.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_ENTER, InputEvent.CTRL_DOWN_MASK));
            
            popup.add(openFileFolder);
        }

        JMenuItem displayFileDetails = new JMenuItem(
                Messages.getString("FileAutocompleter.DisplayFileDetails").replace("#1", this.displayString), 
                Resources.FileDetailsIcon);
        
        displayFileDetails.setFont(openFile.getFont().deriveFont(Font.PLAIN));
        displayFileDetails.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                FileSuggestion.this.displayFileDetails(searchDialog.getFrame());
                
                if (searchDialog != null)
                    searchDialog.acceptCommand(FileSuggestion.this);
            }
        });
        displayFileDetails.setAccelerator(KeyStroke.getKeyStroke(KeyEvent.VK_ENTER, InputEvent.ALT_DOWN_MASK));

        popup.add(displayFileDetails);

        popup.addSeparator();

        JMenuItem copyPathToClipboard = new JMenuItem(
                Messages.getString("FileAutocompleter.CopyPathToCliboard").replace("#1", this.displayString), 
                Resources.ClipboardIcon);
        
        copyPathToClipboard.setFont(openFile.getFont().deriveFont(Font.PLAIN));
        copyPathToClipboard.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                FileSuggestion.this.copyPathToClipboard();
                
                if (searchDialog != null)
                    searchDialog.acceptCommand(FileSuggestion.this);
            }
        });
        
        popup.add(copyPathToClipboard);

        JMenuItem copyPathToClipboardAsCString = new JMenuItem(
                Messages.getString("FileAutocompleter.CopyPathToClipboardAsCString").replace("#1", this.displayString), 
                Resources.ClipboardIcon);
        
        copyPathToClipboardAsCString.setFont(openFile.getFont().deriveFont(Font.PLAIN));
        copyPathToClipboardAsCString.addActionListener(new ActionListener()
        {
            @Override
            public void actionPerformed(ActionEvent e)
            {
                FileSuggestion.this.copyPathToClipboardAsCString();
                
                if (searchDialog != null)
                    searchDialog.acceptCommand(FileSuggestion.this);
            }
        });
        
        popup.add(copyPathToClipboardAsCString);
        
        popup.addSeparator();
        
        if (!(this instanceof FileShortcut))
        {
            JMenuItem addShortcut = new JMenuItem(
                    Messages.getString("FileAutocompleter.AddShortcut").replace("#1", this.getDefaultAliasName()), 
                    Resources.ShortcutIconPressed);
            
            addShortcut.setFont(openFile.getFont().deriveFont(Font.PLAIN));
            addShortcut.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    FileShortcutsAutocompleter.addSuggestion(
                            FileSuggestion.this, FileSuggestion.this.getDefaultAliasName());
                    
                    if (searchDialog != null)
                        searchDialog.autocomplete();
                }
            });
            
            popup.add(addShortcut);
            
            JMenuItem addShortcutAs = new JMenuItem(
                    Messages.getString("FileAutocompleter.AddShortcutAs").replace("#1", this.getDefaultAliasName()), 
                    Resources.ShortcutIconPressed);
            
            addShortcutAs.setFont(openFile.getFont().deriveFont(Font.PLAIN));
            addShortcutAs.addActionListener(new ActionListener()
            {
                @Override
                public void actionPerformed(ActionEvent e)
                {
                    String alias = JOptionPane.showInputDialog(searchDialog.getFrame(), 
                            Messages.getString("FileAutocompleter.AddShortcutAs"), 
                            FileSuggestion.this.getDefaultAliasName());
                    
                    if (alias != null && !alias.trim().isEmpty())
                    {
                        FileShortcutsAutocompleter.addSuggestion(
                                FileSuggestion.this, alias.split(","));
                    
                        if (searchDialog != null)
                            searchDialog.autocomplete();
                    }
                }
            });
            
            popup.add(addShortcutAs);
        }
    }
    
    static private boolean isMediaFile(File file)
    {
    	for (String extension : FileSuggestion.mediaFileExtensions)
		{
			if (file.getName().toLowerCase().endsWith(extension.toLowerCase()))
				return true;
		}
    	
    	return false;
    }
    
    private boolean containsMediaFiles() 
    {
    	if (FileSuggestion.mediaFileExtensions != null)
    	{
			for (File file : this.file.listFiles())
			{
				if (isMediaFile(file))
					return true;
			}
    	}
    	
		return false;
	}

	public String getDefaultAliasName()
    {
        return this.file.getName().replaceAll("\\..*", "");
    }

    @Override
    public String getHintText()
    {
        try
        {
            if (!this.file.getCanonicalPath().equals(new File(this.displayString).getCanonicalPath()) || this.displayString.contains("%"))
                return this.file.toString() + (this.file.isDirectory() ? File.separator : "");
        }
        catch (IOException e)
        {
        }

        return null;
    }

    @Override
    public Suggestion expand(String displayString)
    {
        FileSuggestion fileSuggestion = new FileSuggestion(this.file.toString() + (this.file.isDirectory() ? File.separator : ""), 
                this.file, this.canBeSavedInHistory());
        
        return fileSuggestion;
    }
    
    @Override
    public Suggestion completeSuggestion()
    {
        try
        {
            if (this.file.getCanonicalPath().equals(new File(this.displayString).getCanonicalPath()) || this.displayString.contains("%"))
            {
                return new FileSuggestion(this.displayString.toString() + 
                        (!this.displayString.endsWith(File.separator) && this.file.isDirectory() ? File.separator : ""), 
                        this.file, this.canBeSavedInHistory);
            }
        }
        catch (IOException e)
        {
        }
            
        return this;
    }

    @Override
    public Suggestion historySuggestion(String text)
    {
        try
        {
            if (this.file.getName().length() > text.length() &&
                    this.file.getName().toLowerCase().startsWith(text.toLowerCase()))
            {
            	return this;
            }
            
            if (this.displayString.length() > text.length() &&
                this.displayString.toLowerCase().startsWith(text.toLowerCase()))
            {
                int indexOfSlash = this.displayString.indexOf(File.separator, text.length() + 1);
                
                if (indexOfSlash == -1)
                    return this;
                
                String filePath = this.displayString.substring(0, indexOfSlash + 1);
                
                File file = new File(filePath).getCanonicalFile();
                
                return new FileSuggestion(filePath +
                        (!filePath.endsWith(File.separator) && file.isDirectory() ? File.separator : ""), file,
                        this.canBeSavedInHistory);
            }
        }
        catch(IOException e)
        {
        }
        
        return null;
    }
}
